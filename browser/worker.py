#!/usr/bin/env python3
"""Run a private framebuffer worker next to a dedicated Plexus sandboxes service."""
from contextlib import asynccontextmanager
import argparse
import asyncio
import fcntl
import json
import logging
import os
from pathlib import Path
import re
import signal
import tempfile

LOG = logging.getLogger("browser")
START = "/usr/local/bin/start-menger-browser </dev/null >/tmp/browser.log 2>&1 &"


class Worker:
    def __init__(self, args):
        self.args = args
        self.owners = set()
        self.connections = set()

    async def command(self, *args):
        proc = await asyncio.create_subprocess_exec(*args, stdout=asyncio.subprocess.PIPE,
                                                    stderr=asyncio.subprocess.PIPE)
        try:
            async with asyncio.timeout(120):
                _, stderr = await proc.communicate()
        finally:
            if proc.returncode is None:
                proc.kill()
                await proc.wait()
        if proc.returncode == 77:
            raise PermissionError("sandboxes session expired")
        if proc.returncode:
            raise RuntimeError(f"synapse failed ({proc.returncode}): {stderr.decode(errors='replace')[:200]}")

    async def rpc(self, method, **params):
        with tempfile.TemporaryDirectory() as tmp:
            args = self.args
            body, out = Path(tmp, "params"), Path(tmp, "result")
            body.write_text(json.dumps(params))
            cmd = ["synapse", "--url", args.service, "--as", args.agent,
                   "--reconnect-for", "5", "-j", "-o", str(out), "-p", "@"+str(body),
                   "sandboxes", *method]
            try:
                await self.command(*cmd)
            except PermissionError:
                # Exit 77 means admission failed before the method ran.
                await self.command("synapse", "--url", args.service, "_login", "sandboxes",
                                   "--key", args.key or args.agent, "--as", args.agent)
                await self.command(*cmd)
            rows = [json.loads(line) for line in out.read_text().splitlines()]
            events = [row["content"] for row in rows if row.get("type") == "data"]
            if (not events and method != ["machines", "list"]) or any(row.get("type") == "error" for row in rows) or any(
                    e.get("type") == "failed" for e in events):
                raise RuntimeError("sandboxes refused " + " ".join(method))
            return events

    async def reconcile(self):
        # This worker owns all instances of its pinned image on this dedicated service.
        # Recover guests left behind by a previous worker or an interrupted create.
        rows = await self.rpc(["machines", "list"])
        guests = [item for row in rows for item in row.get("items", [row])]
        for guest in guests:
            if guest.get("image") == self.args.image and guest.get("id"):
                await self.rpc(["machines", "delete"], id=guest["id"])

    async def framebuffer(self, vm):
        path = self.args.sandboxes_runtime / vm / "v.sock"
        async with asyncio.timeout(60):
            while True:
                try:
                    read, write = await asyncio.open_unix_connection(path)
                except (FileNotFoundError, ConnectionRefusedError):
                    await asyncio.sleep(.2)
                    continue
                try:
                    write.write(b"CONNECT 5900\n")
                    await write.drain()
                    async with asyncio.timeout(2):
                        if (await read.readline()).startswith(b"OK "):
                            greeting = await read.readexactly(12)
                            if re.fullmatch(rb"RFB [0-9]{3}[.][0-9]{3}\n", greeting):
                                return read, write, greeting
                except (OSError, ValueError, asyncio.IncompleteReadError):
                    pass
                write.close()
                await asyncio.sleep(.2)

    @asynccontextmanager
    async def display(self):
        vm = remote = None
        try:
            events = await self.rpc(["machines", "create"], image=self.args.image, vcpus=2,
                                    mem_mib=1536, egress=self.args.egress)
            vm = next(e["id"] for e in events if e.get("type") == "mounted")
            if not re.fullmatch(r"vm[0-9a-f]+", vm):
                raise RuntimeError("unexpected guest identifier")
            started = await self.rpc(["vm", vm, "exec"], argv=["/bin/sh", "-c", START])
            if not any(e.get("type") == "exited" and e.get("code") == 0 for e in started):
                raise RuntimeError("browser startup failed")
            pixels, remote, greeting = await self.framebuffer(vm)
            yield pixels, remote, greeting
        finally:
            if remote:
                remote.close()
            if vm:
                await self.rpc(["machines", "delete"], id=vm)

    async def session(self, incoming, client):
        task = asyncio.current_task()
        self.connections.add(task)
        owner = None
        admitted = False
        try:
            async with asyncio.timeout(5):
                owner = json.loads(await incoming.readline())["owner"]
            if not isinstance(owner, str) or not 0 < len(owner) <= 1024:
                return
            if owner in self.owners or len(self.owners) >= self.args.capacity:
                return
            self.owners.add(owner)
            admitted = True
            async with self.display() as (pixels, remote, greeting):
                client.write(greeting)
                await client.drain()
                async with asyncio.timeout(self.args.lifetime):
                    await bridge(pixels, client, incoming, remote)
        except (TimeoutError, ConnectionError, ValueError, KeyError, RuntimeError, StopIteration, OSError) as err:
            LOG.warning("session ended: %s", err)
        finally:
            client.close()
            if admitted:
                self.owners.discard(owner)
            self.connections.discard(task)


async def bridge(first_reader, first_writer, second_reader, second_writer, *, half_close=False):
    tasks = [asyncio.create_task(copy(first_reader, first_writer, half_close)),
             asyncio.create_task(copy(second_reader, second_writer, half_close))]
    try:
        await asyncio.wait(tasks, return_when=asyncio.FIRST_EXCEPTION if half_close else asyncio.FIRST_COMPLETED)
    finally:
        for task in tasks:
            task.cancel()
        await asyncio.gather(*tasks, return_exceptions=True)


async def copy(source, target, half_close):
    while chunk := await source.read(65536):
        target.write(chunk)
        await target.drain()
    if half_close:
        target.write_eof()
        await target.drain()


async def main(args, worker_type=Worker):
    args.socket.parent.mkdir(parents=True, exist_ok=True, mode=0o700)
    with args.socket.with_suffix(".lock").open("a") as lock:
        fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
        worker = worker_type(args)
        await worker.reconcile()
        args.socket.unlink(missing_ok=True)
        stopped = asyncio.Event()
        loop = asyncio.get_running_loop()
        for sig in (signal.SIGTERM, signal.SIGINT):
            loop.add_signal_handler(sig, stopped.set)
        server = await asyncio.start_unix_server(worker.session, path=args.socket, limit=4096)
        try:
            os.chmod(args.socket, 0o600)
            await stopped.wait()
        finally:
            server.close()
            for task in list(worker.connections):
                task.cancel()
            await asyncio.gather(*list(worker.connections), return_exceptions=True)
            await server.wait_closed()
            args.socket.unlink(missing_ok=True)
        # Recover sessions that were still starting when shutdown began.
        await worker.reconcile()


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--socket", required=True, type=Path)
    parser.add_argument("--sandboxes-runtime", required=True, type=Path)
    parser.add_argument("--service", required=True)
    parser.add_argument("--agent", required=True)
    parser.add_argument("--key", help="Synapse key name for renewal (defaults to agent)")
    parser.add_argument("--image", required=True)
    parser.add_argument("--egress", action="append", default=[], help="allowed HTTPS destination, repeatable")
    parser.add_argument("--capacity", type=int, default=3)
    parser.add_argument("--lifetime", type=int, default=1800, help="maximum session duration in seconds")
    logging.basicConfig(level=logging.INFO)
    asyncio.run(main(parser.parse_args()))
