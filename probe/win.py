"""Scratch: opens a program of Windows as a double click does, looks at the screen, moves the mouse. Standard library only."""
import base64, ctypes, ctypes.wintypes as w, struct, sys, time, zlib

u, g, s, k = (ctypes.WinDLL(n, use_last_error=True) for n in ('user32', 'gdi32', 'shell32', 'kernel32'))
u.GetDC.restype = g.CreateCompatibleDC.restype = g.CreateCompatibleBitmap.restype = g.SelectObject.restype = w.HANDLE
u.GetDC.argtypes = [w.HWND]
g.CreateCompatibleDC.argtypes = [w.HDC]
g.CreateCompatibleBitmap.argtypes = [w.HDC, ctypes.c_int, ctypes.c_int]
g.SelectObject.argtypes = [w.HDC, w.HANDLE]
g.BitBlt.argtypes = [w.HDC] + [ctypes.c_int] * 4 + [w.HDC, ctypes.c_int, ctypes.c_int, w.DWORD]
g.GetDIBits.argtypes = [w.HDC, w.HANDLE, w.UINT, w.UINT, ctypes.c_void_p, ctypes.c_void_p, w.UINT]
k.WaitForSingleObject.argtypes = [w.HANDLE, w.DWORD]
k.GetExitCodeProcess.argtypes = [w.HANDLE, ctypes.POINTER(w.DWORD)]
k.GetProcessId.argtypes = [w.HANDLE]
u.SetProcessDPIAware()


class Execute(ctypes.Structure):
    _fields_ = [('cbSize', w.DWORD), ('fMask', w.ULONG), ('hwnd', w.HWND), ('lpVerb', w.LPCWSTR), ('lpFile', w.LPCWSTR),
                ('lpParameters', w.LPCWSTR), ('lpDirectory', w.LPCWSTR), ('nShow', ctypes.c_int), ('hInstApp', w.HINSTANCE),
                ('lpIDList', ctypes.c_void_p), ('lpClass', w.LPCWSTR), ('hkeyClass', w.HKEY), ('dwHotKey', w.DWORD),
                ('hIcon', w.HANDLE), ('hProcess', w.HANDLE)]


def opens(file, parameters=None, folder=None):
    """What the shell does at a double click; the process."""
    e = Execute(cbSize=ctypes.sizeof(Execute), fMask=0x40 | 0x400, lpVerb='open', lpFile=file, lpParameters=parameters,
                lpDirectory=folder, nShow=1)
    if not s.ShellExecuteExW(ctypes.byref(e)):
        raise ctypes.WinError(ctypes.get_last_error())
    return e.hProcess


def ended(process, seconds):
    """Its exit code, or None where it still runs."""
    if k.WaitForSingleObject(process, int(seconds * 1000)):
        return None
    code = w.DWORD()
    k.GetExitCodeProcess(process, ctypes.byref(code))
    return code.value


def windows(pid=None):
    found = []
    @ctypes.WINFUNCTYPE(w.BOOL, w.HWND, w.LPARAM)
    def each(h, _):
        of = w.DWORD()
        u.GetWindowThreadProcessId(h, ctypes.byref(of))
        if u.IsWindowVisible(h) and (pid is None or of.value == pid):
            text, name, r = ctypes.create_unicode_buffer(300), ctypes.create_unicode_buffer(300), w.RECT()
            u.GetWindowTextW(h, text, 300)
            u.GetClassNameW(h, name, 300)
            u.GetWindowRect(h, ctypes.byref(r))
            found.append((h, of.value, name.value, text.value, (r.left, r.top, r.right, r.bottom)))
        return True
    u.EnumWindows(each, 0)
    return found


def window(process, seconds=60):
    pid, end = k.GetProcessId(process), time.time() + seconds
    while time.time() < end:
        for of in windows(pid):
            if of[2] != 'ConsoleWindowClass':
                return of
        if (code := ended(process, 0)) is not None:
            raise SystemExit(f'it ended with {code} before a window came')
        time.sleep(0.2)
    raise SystemExit(f'no window after {seconds} s: {windows()}')


def client(h):
    r, p = w.RECT(), w.POINT(0, 0)
    u.GetClientRect(h, ctypes.byref(r))
    u.ClientToScreen(h, ctypes.byref(p))
    return p.x, p.y, r.right, r.bottom


class Shot:
    """The screen, or a part of it, as it is now."""
    def __init__(self, x=0, y=0, width=None, height=None):
        width, height = width or u.GetSystemMetrics(0), height or u.GetSystemMetrics(1)
        screen = u.GetDC(None)
        dc = g.CreateCompatibleDC(screen)
        bitmap = g.CreateCompatibleBitmap(screen, width, height)
        g.SelectObject(dc, bitmap)
        ok = g.BitBlt(dc, 0, 0, width, height, screen, x, y, 0x00CC0020 | 0x40000000)
        head = struct.pack('<IiiHHIIiiII', 40, width, -height, 1, 32, 0, 0, 0, 0, 0, 0)
        self.bits = ctypes.create_string_buffer(width * height * 4)
        lines = g.GetDIBits(dc, bitmap, 0, height, self.bits, ctypes.create_string_buffer(head, 64), 0)
        self.width, self.height, self.ok = width, height, (ok, lines)

    def at(self, x, y):
        i = 4 * (int(y) * self.width + int(x))
        b, g_, r = self.bits.raw[i:i + 3]
        return r, g_, b

    def png(self):
        raw = self.bits.raw
        rows = bytearray()
        for y in range(self.height):
            line = bytearray(raw[y * self.width * 4:(y + 1) * self.width * 4])
            out = bytearray(self.width * 3)
            out[0::3], out[1::3], out[2::3] = line[2::4], line[1::4], line[0::4]
            rows += b'\0' + out
        def chunk(kind, data):
            return struct.pack('>I', len(data)) + kind + data + struct.pack('>I', zlib.crc32(kind + data))
        return (b'\x89PNG\r\n\x1a\n' + chunk(b'IHDR', struct.pack('>IIBBBBB', self.width, self.height, 8, 2, 0, 0, 0))
                + chunk(b'IDAT', zlib.compress(bytes(rows), 9)) + chunk(b'IEND', b''))


def tells(name, data):
    """A file into the log, as this container reads no artifacts."""
    text = base64.b64encode(data).decode()
    print(f'@@BEGIN {name}')
    for i in range(0, len(text), 4000):
        print('@@ ' + text[i:i + 4000])
    print(f'@@END {name}', flush=True)


def drag(x0, y0, x1, y1, steps=20):
    u.SetCursorPos(int(x0), int(y0))
    time.sleep(0.2)
    u.mouse_event(2, 0, 0, 0, 0)
    for i in range(1, steps + 1):
        u.SetCursorPos(int(x0 + (x1 - x0) * i / steps), int(y0 + (y1 - y0) * i / steps))
        time.sleep(0.02)
    time.sleep(0.2)
    u.mouse_event(4, 0, 0, 0, 0)


def closes(h):
    u.PostMessageW(h, 0x0010, 0, 0)
