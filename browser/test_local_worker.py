import argparse
import asyncio
from pathlib import Path
import socket
import tempfile
import unittest
from unittest.mock import AsyncMock, patch

from local_worker import LocalWorker, guest_socket, local_port, public_address, site


class LocalRouteTests(unittest.IsolatedAsyncioTestCase):
    def test_exact_sites_and_ports(self):
        self.assertEqual(site("Example.ORG."), "example.org")
        for value in ("*.example.org", "127.0.0.1", "localhost", "app.localhost", "example.org:80"):
            with self.subTest(value=value), self.assertRaises(argparse.ArgumentTypeError):
                site(value)
        self.assertEqual(local_port("3000"), 3000)
        for port in ("0", "5901", "65536"):
            with self.subTest(port=port), self.assertRaises(argparse.ArgumentTypeError):
                local_port(port)

    async def test_rejects_a_mixed_public_and_internal_dns_answer(self):
        for ip in ("127.0.0.1", "10.0.0.1", "169.254.1.1", "224.0.0.1"):
            records = [(socket.AF_INET, socket.SOCK_STREAM, 6, "", (a, 443)) for a in ("1.1.1.1", ip)]
            with self.subTest(ip=ip), patch.object(asyncio.get_running_loop(), "getaddrinfo",
                                                   AsyncMock(return_value=records)):
                with self.assertRaises(ValueError):
                    await public_address("example.org")

    async def test_rejects_guest_symlink_to_host_socket(self):
        with tempfile.TemporaryDirectory() as tmp:
            target = Path(tmp, "host.sock")
            link = Path(tmp, "guest.sock")
            link.symlink_to(target)
            with socket.socket(socket.AF_UNIX) as host:
                host.bind(str(target))
                host.listen()
                with self.assertRaises(ValueError):
                    await guest_socket(link)

    async def test_forward_delivers_response_after_request_eof(self):
        result = asyncio.get_running_loop().create_future()

        async def guest(reader, writer):
            writer.write(b"hello")
            writer.write_eof()
            result.set_result(await reader.read())
            writer.close()

        async def service(reader, writer):
            writer.write((await reader.read()).upper())
            writer.close()

        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp, "route-0-1.sock")
            async with await asyncio.start_server(service, "127.0.0.1", 0) as upstream:
                port = upstream.sockets[0].getsockname()[1]
                async with await asyncio.start_unix_server(guest, path=path):
                    async with asyncio.timeout(3):
                        await LocalWorker.forward(path, None, port)
                        self.assertEqual(await result, b"HELLO")
