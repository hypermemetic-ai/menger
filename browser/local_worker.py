#!/usr/bin/env python3
"""Serve disposable Firefox sessions on a single-user Linux Menger installation."""
import argparse
import asyncio
from contextlib import asynccontextmanager
import errno
import hashlib
import ipaddress
import logging
import os
from pathlib import Path
import re
import socket
import stat
import tempfile
from uuid import uuid4

from worker import Worker, bridge, main


def site(value):
    name = value.lower().rstrip(".")
    label = r"[a-z0-9](?:[a-z0-9-]{0,61}[a-z0-9])?"
    if (len(name) > 253 or not re.fullmatch(rf"(?:{label}\.)+{label}", name)
            or name.rsplit(".", 1)[1].isdigit() or name.endswith(".localhost")):
        raise argparse.ArgumentTypeError("expected an exact DNS hostname")
    return name


def local_port(value):
    port = int(value)
    if not 1 <= port <= 65535 or port == 5901:
        raise argparse.ArgumentTypeError("expected a TCP port from 1 to 65535, excluding the display port 5901")
    return port


async def public_address(name):
    results = await asyncio.get_running_loop().getaddrinfo(name, 443, family=socket.AF_INET,
                                                          type=socket.SOCK_STREAM)
    addresses = [record[4][0] for record in results]
    if not addresses:
        raise ValueError("site has no IPv4 address")
    for address in addresses:
        ip = ipaddress.ip_address(address)
        if not ip.is_global or ip.is_multicast:
            raise ValueError("site resolves to a non-public address")
        # A globally routed address can belong to the self-host machine itself.
        with socket.socket(socket.AF_INET, socket.SOCK_DGRAM) as probe:
            try:
                probe.bind((address, 0))
            except OSError as error:
                if error.errno != errno.EADDRNOTAVAIL:
                    raise
            else:
                raise ValueError("site resolves to the host machine")
    return addresses[0]


async def guest_socket(path):
    # Pin the inode, so a guest-controlled symlink or a replacement between the
    # check and connect cannot redirect the worker to a host Unix socket.
    fd = os.open(path, os.O_PATH | os.O_NOFOLLOW)
    try:
        if not stat.S_ISSOCK(os.fstat(fd).st_mode):
            raise ValueError("expected a guest socket")
        return await asyncio.open_unix_connection(f"/proc/self/fd/{fd}")
    finally:
        os.close(fd)


async def podman(*arguments):
    proc = await asyncio.create_subprocess_exec("podman", *arguments, stdout=asyncio.subprocess.PIPE,
                                                stderr=asyncio.subprocess.PIPE)
    try:
        async with asyncio.timeout(60):
            output, error = await proc.communicate()
    finally:
        if proc.returncode is None:
            proc.kill()
            await proc.wait()
    if proc.returncode:
        raise RuntimeError(error.decode(errors="replace").strip()[:500] or f"podman {arguments[0]} failed ({proc.returncode})")
    return output.decode().strip()


class LocalWorker(Worker):
    def __init__(self, args):
        super().__init__(args)
        identity = hashlib.sha256(os.fsencode(args.socket.resolve())).hexdigest()[:24]
        self.label = "sh.menger.browser.worker=" + identity

    async def reconcile(self):
        if await podman("info", "--format", "{{.Host.Security.Rootless}}") != "true":
            raise RuntimeError("the local worker requires rootless Podman")
        await podman("image", "exists", self.args.image)
        ids = (await podman("ps", "-aq", "--filter", "label=" + self.label)).split()
        if ids:
            await podman("rm", "-f", "--ignore", *ids)

    @staticmethod
    async def forward(path, host, port):
        writer = None
        upstream = None
        try:
            async with asyncio.timeout(10):
                reader, writer = await guest_socket(path)
                path.unlink(missing_ok=True)
                address = await public_address(host) if host else "127.0.0.1"
                response, upstream = await asyncio.open_connection(address, port)
            await bridge(reader, upstream, response, writer, half_close=True)
        except (OSError, TimeoutError, ValueError):
            pass
        finally:
            if writer:
                writer.close()
            if upstream:
                upstream.close()

    async def forwards(self, directory, endpoints):
        # The container listens on Unix sockets. Connecting from the host in this
        # direction works under SELinux without granting container-to-host access.
        active = {}
        try:
            while True:
                for path in directory.glob("route-*-*.sock"):
                    match = re.fullmatch(r"route-([0-9]{1,6})-[0-9]{1,10}\.sock", path.name)
                    if not match or path in active or len(active) >= 64:
                        continue
                    index = int(match[1])
                    if index < len(endpoints):
                        _, host, port = endpoints[index]
                        active[path] = asyncio.create_task(self.forward(path, host, port))
                active = {path: task for path, task in active.items() if not task.done()}
                await asyncio.sleep(.05)
        finally:
            for task in active.values():
                task.cancel()
            await asyncio.gather(*active.values(), return_exceptions=True)

    @asynccontextmanager
    async def display(self):
        name = "menger-browser-" + uuid4().hex
        with tempfile.TemporaryDirectory(prefix="mb-", dir=self.args.socket.parent) as tmp:
            routes, display = Path(tmp, "routes"), Path(tmp, "display")
            routes.mkdir(mode=0o700)
            display.mkdir(mode=0o700)
            ports, hosts = [], ["127.0.0.1 localhost", "::1 localhost"]
            endpoints = [("127.0.0.1", None, port) for port in self.args.allow_local_port]
            for index, host in enumerate(self.args.allow_site):
                address = str(ipaddress.IPv4Address("127.64.0.1") + index)
                hosts.append(f"{address} {host}")
                endpoints.append((address, host, 443))
            for index, (address, host, port) in enumerate(endpoints):
                ports.append(f"{index} {address} {port}\n")
            (routes / "ports").write_text("".join(ports))
            (routes / "hosts").write_text("\n".join(hosts) + "\n")
            (routes / "resolv.conf").touch()
            forwarder = asyncio.create_task(self.forwards(display, endpoints)) if endpoints else None
            remote = None
            try:
                await podman("run", "--detach", "--rm", "--pull=never", "--name", name,
                             "--label", self.label, "--network=none", "--http-proxy=false",
                             "--userns=keep-id:uid=1000,gid=1000", "--user=1000:1000", "--read-only",
                             "--cap-drop=all", "--cap-add=SYS_CHROOT", "--security-opt=no-new-privileges",
                             "--sysctl=net.ipv4.ip_unprivileged_port_start=0", "--memory=1g",
                             "--pids-limit=512", "--shm-size=192m", "--tmpfs=/tmp:rw,nosuid,nodev,mode=1777",
                             "--timeout", str(self.args.lifetime + 90),
                             "-v", f"{routes}:/run/menger-routes:ro,Z",
                             "-v", f"{display}:/run/menger-display:rw,Z",
                             "-v", f"{routes}/hosts:/etc/hosts:ro,Z",
                             "-v", f"{routes}/resolv.conf:/etc/resolv.conf:ro,Z",
                             self.args.image, "/usr/local/bin/start-menger-browser", "--local")
                async with asyncio.timeout(60):
                    while True:
                        try:
                            pixels, remote = await guest_socket(display / "rfb.sock")
                            break
                        except (FileNotFoundError, ConnectionRefusedError):
                            await asyncio.sleep(.2)
                    greeting = await pixels.readexactly(12)
                    if not re.fullmatch(rb"RFB [0-9]{3}[.][0-9]{3}\n", greeting):
                        raise RuntimeError("invalid framebuffer greeting")
                yield pixels, remote, greeting
            finally:
                if remote:
                    remote.close()
                if forwarder:
                    forwarder.cancel()
                    await asyncio.gather(forwarder, return_exceptions=True)
                await podman("rm", "-f", "--ignore", "--time=0", name)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--socket", type=Path, required=True)
    parser.add_argument("--image", default="localhost/menger-browser:local")
    parser.add_argument("--allow-site", type=site, action="append", default=[], help="exact public HTTPS host")
    parser.add_argument("--allow-local-port", type=local_port, action="append", default=[], help="host loopback port")
    parser.add_argument("--lifetime", type=int, default=1800, help="maximum session duration in seconds")
    args = parser.parse_args()
    args.capacity = 1
    args.allow_site = list(dict.fromkeys(args.allow_site))
    args.allow_local_port = list(dict.fromkeys(args.allow_local_port))
    if args.lifetime < 1:
        parser.error("lifetime must be positive")
    logging.basicConfig(level=logging.INFO)
    asyncio.run(main(args, LocalWorker))
