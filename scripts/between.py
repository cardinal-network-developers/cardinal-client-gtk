"""Between a window and its service: every message passed on as it is, but
for what a drive has the service say that no two or three services on one
machine bring about (whom the person's devices passed messages between,
D89). It also keeps the replies it passes on, for the window's own test
that reads every reply both ways (src/same_reading.rs), where a path is
given in KEEP_REPLIES.
"""
import os
import socket
import threading

import api


class Between:
    """Listens at `at`, passes on to `to`. `alter(name, request, reply)`
    may change a reply's record, by number, or give another. `refuse(name,
    request)` may say why a request is refused, which the service then
    never hears."""

    def __init__(self, at, to, alter=None, refuse=None):
        self.to = str(to)
        self.alter = alter
        self.refuse = refuse
        self.sock = at
        self.keep = os.environ.get("KEEP_REPLIES")
        self.kept = set()
        self.listener = socket.socket(socket.AF_UNIX, socket.SOCK_SEQPACKET)
        self.listener.bind(str(at))
        self.listener.listen(64)
        threading.Thread(target=self._accept, daemon=True).start()

    def _accept(self):
        while True:
            try:
                c, _ = self.listener.accept()
            except OSError:
                return
            s = socket.socket(socket.AF_UNIX, socket.SOCK_SEQPACKET)
            try:
                s.connect(self.to)
            except OSError:
                c.close()
                continue
            asked = [None]
            threading.Thread(target=self._up, args=(c, s, asked), daemon=True).start()
            threading.Thread(target=self._down, args=(c, s, asked), daemon=True).start()

    def _up(self, c, s, asked):
        try:
            while m := c.recv(api.MAX_MESSAGE + 1):
                asked[0] = m
                why = self._refused(m)
                if why is not None:
                    c.send(api.encode({0: 1, 1: why}))
                    continue
                s.send(m)
        except OSError:
            pass
        finally:
            _shut(s)

    def _down(self, c, s, asked):
        try:
            while m := s.recv(api.MAX_MESSAGE + 1):
                c.send(self._altered(asked[0], m))
        except OSError:
            pass
        finally:
            _shut(c)

    def _refused(self, m):
        if not self.refuse:
            return None
        try:
            req = api.decode(m)
            return self.refuse(api.BY_NUMBER[req[0]]["name"], req)
        except (KeyError, TypeError, ValueError, IndexError):
            return None

    def _altered(self, asked, m):
        try:
            req = api.decode(asked)
            name = api.BY_NUMBER[req[0]]["name"]
        except (KeyError, TypeError, ValueError, IndexError):
            return m
        if name in ("watch", "call-media"):
            return m
        if self.alter:
            got = self.alter(name, req, api.decode(m))
            if got is not None:
                m = api.encode(got)
        # Never `space-erase`, whose request has the recovery words.
        if self.keep and name in ("app-questions", "messages", "app-leave", "app-answer", "copy-keep",
                                  "app-members", "deleted-spaces", "space-bring-back"):
            line = f"{name}\t{asked.hex()}\t{m.hex()}\n"
            if line not in self.kept:
                self.kept.add(line)
                with open(self.keep, "a") as f:
                    f.write(line)
        return m

    def close(self):
        self.listener.close()


def _shut(s):
    try:
        s.shutdown(socket.SHUT_RDWR)
    except OSError:
        pass
