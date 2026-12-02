#!/usr/bin/env python3
"""Professional/Personal modes in a PTY: default hides the Bible, P switches, m lists a book."""
import fcntl, json, os, pty, select, shutil, struct, tempfile, termios, time
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
BIN = Path(os.environ.get('KATA_BIN', ROOT / 'rust/target/release/kata'))
BOOK = ROOT / 'examplePubs/thinklikeaprogrammer.epub'
assert BOOK.exists(), 'sample EPUB required'

with tempfile.TemporaryDirectory(prefix='kata-modes-') as folder:
    tmp = Path(folder)
    (tmp / 'cfg/kata').mkdir(parents=True); (tmp / 'in').mkdir()
    shutil.copy(BOOK, tmp / 'in')
    (tmp / 'cfg/kata/folders.json').write_text(json.dumps({'version': 1, 'ingest': str(tmp / 'in'), 'library': str(tmp / 'lib')}))
    state = tmp / 's.json'
    pid, m = pty.fork()
    if pid == 0:
        os.environ.update(HOME=str(tmp), XDG_CONFIG_HOME=str(tmp / 'cfg'), XDG_STATE_HOME=str(tmp / 'st'), KATA_IMAGES='off')
        os.execv(str(BIN), [str(BIN), '--state', str(state)])
    fcntl.ioctl(m, termios.TIOCSWINSZ, struct.pack('HHHH', 36, 120, 0, 0))
    data = bytearray()

    def send(keys, until, t=20):
        start = len(data)
        os.write(m, keys)
        end = time.monotonic() + t
        while until.encode() not in data[start:]:
            assert time.monotonic() < end, (until, bytes(data[-700:]))
            if select.select([m], [], [], .05)[0]:
                data.extend(os.read(m, 1 << 20))
        return bytes(data[start:])

    frame = send(b'', 'Mode')
    assert 'Mode · Professional'.encode() in frame and b'Bible' not in frame
    assert b'Think Like a Programmer' in frame
    # P switches to Personal mode, which shows the Bible.
    frame = send(b'P', 'Mode · Personal')
    assert b'Bible' in frame
    send(b'P', 'Mode · Professional')
    # Move to the book row (row 2) and put it on the Personal list with m.
    send(b'j', 'Think Like a Programmer')
    frame = send(b'm', 'Personal list')
    listed = Path(str(state) + '.personal').read_text().split()
    assert listed == ['thinklikeaprogrammer'], listed
    # Professional now hides the listed book and the search row that needs a visible book.
    assert b'Think Like a Programmer \xc2\xb7 V.' not in frame and b'Search all books' not in frame
    # Personal mode shows it again, marked Personal.
    frame = send(b'P', 'Mode · Personal')
    assert b'Think Like a Programmer' in frame and b'Personal' in frame
    os.write(m, b'q')
print('modes ok')
