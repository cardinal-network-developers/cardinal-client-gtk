"""A router that lets nobody in, for drives of people who are far apart.

A service with CARDINAL2_TEST_UDP_GATEWAY (debug builds of the node only)
sends all its UDP through that address, each packet behind six bytes, the
address (IPv4) and port it is for, and takes nothing else in; what comes back
has the sender's in front. As many a carrier's router does, this one gives a
new public port for each address sent to, open to that address alone, so two
devices behind two of these never reach each other directly. The node's tests
have the same (crates/cardinal/tests/common/nat.rs, Symmetric). Everything is
on loopback, on ports of DRIVE_PORTS where it is given.
"""
import selectors
import socket
import struct
import threading

import scene

HEADER = 6


class Nat:
    def __init__(self):
        self.inner = self._bound()
        self.gateway = "127.0.0.1:%d" % self.inner.getsockname()[1]
        self.device = None
        self.out = {}
        self.pick = selectors.DefaultSelector()
        self.pick.register(self.inner, selectors.EVENT_READ, None)
        self.on = True
        self.thread = threading.Thread(target=self._run, daemon=True)
        self.thread.start()

    @staticmethod
    def _bound():
        s = socket.socket(socket.AF_INET, socket.SOCK_DGRAM)
        s.bind(("127.0.0.1", scene.free_port()))
        s.setblocking(False)
        return s

    def env(self):
        """What a service behind it is started with."""
        return {"CARDINAL2_TEST_UDP_GATEWAY": self.gateway}

    def _run(self):
        while self.on:
            for key, _ in self.pick.select(0.5):
                for _ in range(64):
                    try:
                        data, sender = key.fileobj.recvfrom(4096)
                    except (BlockingIOError, ConnectionRefusedError):
                        break
                    self._pass(key.data, data, sender)

    def _pass(self, public_for, data, sender):
        try:
            if public_for is None:
                if len(data) < HEADER:
                    return
                self.device = sender
                to = (socket.inet_ntoa(data[:4]), struct.unpack("<H", data[4:6])[0])
                if to not in self.out:
                    self.out[to] = self._bound()
                    self.pick.register(self.out[to], selectors.EVENT_READ, to)
                self.out[to].sendto(data[HEADER:], to)
            elif sender == public_for and self.device:
                head = socket.inet_aton(sender[0]) + struct.pack("<H", sender[1])
                self.inner.sendto(head + data, self.device)
        except OSError:
            pass  # a packet lost, as on any network

    def close(self):
        self.on = False
        self.thread.join(2)
        for s in [self.inner, *self.out.values()]:
            s.close()
