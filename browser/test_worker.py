import asyncio
import json
from types import SimpleNamespace
import unittest
from unittest.mock import AsyncMock, Mock

from worker import Worker


class SessionTests(unittest.IsolatedAsyncioTestCase):
    def setUp(self):
        self.worker = Worker(SimpleNamespace(capacity=2, image="browser:test", egress=[], lifetime=10))
        self.worker.rpc = AsyncMock()
        self.client = Mock()

    async def open(self, owner):
        reader = asyncio.StreamReader()
        reader.feed_data(json.dumps({"owner": owner}).encode() + b"\n")
        reader.feed_eof()
        await self.worker.session(reader, self.client)
        self.client.close.assert_called()

    async def test_second_connection_preserves_active_owner(self):
        self.worker.owners.add("alice")
        await self.open("alice")
        self.assertEqual(self.worker.owners, {"alice"})
        self.worker.rpc.assert_not_awaited()

    async def test_capacity_exhausted(self):
        self.worker.owners.update(["alice", "bob"])
        await self.open("chris")
        self.worker.rpc.assert_not_awaited()

    async def test_refused_start_destroys_guest_and_releases_quota(self):
        self.worker.rpc.side_effect = [[{"type": "mounted", "id": "vm1234"}], [{"type": "exited", "code": 1}], []]
        await self.open("alice")
        self.worker.rpc.assert_awaited_with(["machines", "delete"], id="vm1234")
        self.assertFalse(self.worker.owners)

    async def test_restart_preserves_other_images(self):
        self.worker.rpc.side_effect = [[{"id": "vm1234", "image": "other"},
                                        {"id": "vmabcd", "image": "browser:test"}], []]
        await self.worker.reconcile()
        self.assertEqual(self.worker.rpc.await_count, 2)
        self.worker.rpc.assert_awaited_with(["machines", "delete"], id="vmabcd")
