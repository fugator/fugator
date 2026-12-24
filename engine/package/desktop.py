"""The desktop of Windows for trial.py: programs opened as a click does it, windows, the mouse and the screen."""
import ctypes
import ctypes.wintypes as w
import struct
import subprocess
import time
import typing
import zlib

USER, GDI, SHELL, KERNEL = (ctypes.WinDLL(name, use_last_error=True)
                            for name in ('user32', 'gdi32', 'shell32', 'kernel32'))
for call, gives, takes in [
        (USER.GetDC, w.HDC, [w.HWND]), (USER.ReleaseDC, ctypes.c_int, [w.HWND, w.HDC]),
        (USER.PostMessageW, w.BOOL, [w.HWND, w.UINT, w.WPARAM, w.LPARAM]), (USER.SetForegroundWindow, w.BOOL, [w.HWND]),
        (GDI.CreateCompatibleDC, w.HDC, [w.HDC]), (GDI.DeleteDC, w.BOOL, [w.HDC]),
        (GDI.DeleteObject, w.BOOL, [w.HANDLE]),
        (GDI.CreateCompatibleBitmap, w.HANDLE, [w.HDC, ctypes.c_int, ctypes.c_int]),
        (GDI.SelectObject, w.HANDLE, [w.HDC, w.HANDLE]),
        (GDI.BitBlt, w.BOOL, [w.HDC, *[ctypes.c_int] * 4, w.HDC, ctypes.c_int, ctypes.c_int, w.DWORD]),
        (GDI.GetDIBits, ctypes.c_int, [w.HDC, w.HANDLE, w.UINT, w.UINT, ctypes.c_void_p, ctypes.c_void_p, w.UINT]),
        (KERNEL.WaitForSingleObject, w.DWORD, [w.HANDLE, w.DWORD]), (KERNEL.GetProcessId, w.DWORD, [w.HANDLE]),
        (KERNEL.GetExitCodeProcess, w.BOOL, [w.HANDLE, ctypes.POINTER(w.DWORD)]),
        (KERNEL.TerminateProcess, w.BOOL, [w.HANDLE, w.UINT])]:
    call.restype, call.argtypes = gives, takes
USER.SetProcessDPIAware()                                   # else Windows would tell places on a screen of its own


class Execute(ctypes.Structure):
    """SHELLEXECUTEINFOW."""
    _fields_ = [('cbSize', w.DWORD), ('fMask', w.ULONG), ('hwnd', w.HWND), ('lpVerb', w.LPCWSTR), ('lpFile', w.LPCWSTR),
                ('lpParameters', w.LPCWSTR), ('lpDirectory', w.LPCWSTR), ('nShow', ctypes.c_int),
                ('hInstApp', w.HINSTANCE), ('lpIDList', ctypes.c_void_p), ('lpClass', w.LPCWSTR), ('hkeyClass', w.HKEY),
                ('dwHotKey', w.DWORD), ('hIcon', w.HANDLE), ('hProcess', w.HANDLE)]


class Of(typing.NamedTuple):
    """A window that one can see."""
    handle: int
    process: int
    kind: str
    title: str
    place: tuple                                            # left, top, right, bottom


def open_as_a_click(program, *parameters):
    """Lets the shell open it, as the Explorer does at a double click, and gives the process."""
    said = Execute(cbSize=ctypes.sizeof(Execute), fMask=0x40, lpVerb='open', lpFile=str(program), nShow=1,
                   lpParameters=subprocess.list2cmdline(map(str, parameters)), lpDirectory=str(program.parent))
    if not SHELL.ShellExecuteExW(ctypes.byref(said)):
        raise ctypes.WinError(ctypes.get_last_error())
    return said.hProcess


def ended(process, seconds):
    """With what it has ended, or None where it still runs after this time."""
    if KERNEL.WaitForSingleObject(process, int(1000 * seconds)):
        return None
    code = w.DWORD()
    KERNEL.GetExitCodeProcess(process, ctypes.byref(code))
    return code.value


def end(process):
    KERNEL.TerminateProcess(process, 1)
    ended(process, 10)


def windows(process=None):
    """The windows one can see, of one process or of all."""
    number, found = process and KERNEL.GetProcessId(process), []

    @ctypes.WINFUNCTYPE(w.BOOL, w.HWND, w.LPARAM)
    def each(handle, _):
        whose, place = w.DWORD(), w.RECT()
        USER.GetWindowThreadProcessId(w.HWND(handle), ctypes.byref(whose))
        if USER.IsWindowVisible(w.HWND(handle)) and number in (None, whose.value):
            kind, title = ctypes.create_unicode_buffer(256), ctypes.create_unicode_buffer(256)
            USER.GetClassNameW(w.HWND(handle), kind, 256)
            USER.GetWindowTextW(w.HWND(handle), title, 256)
            USER.GetWindowRect(w.HWND(handle), ctypes.byref(place))
            found.append(Of(handle, whose.value, kind.value, title.value,
                            (place.left, place.top, place.right, place.bottom)))
        return True
    USER.EnumWindows(each, 0)
    return found


def inside(window):
    """Where on the screen the inside of a window is: left, top, width, height."""
    size, corner = w.RECT(), w.POINT(0, 0)
    USER.GetClientRect(w.HWND(window.handle), ctypes.byref(size))
    USER.ClientToScreen(w.HWND(window.handle), ctypes.byref(corner))
    return corner.x, corner.y, size.right, size.bottom


def close(window):
    USER.PostMessageW(window.handle, 0x0010, 0, 0)          # WM_CLOSE, as the cross at its corner


def to_the_front(window):
    USER.SetForegroundWindow(window.handle)


def drag(x, y, to_x, to_y, steps=8):
    """Presses the left button at one place and lets go at another."""
    USER.SetCursorPos(x, y)
    time.sleep(0.05)
    USER.mouse_event(0x0002, 0, 0, 0, 0)
    for i in range(1, steps + 1):
        time.sleep(0.02)
        USER.SetCursorPos(x + (to_x - x) * i // steps, y + (to_y - y) * i // steps)
    time.sleep(0.05)
    USER.mouse_event(0x0004, 0, 0, 0, 0)


def click(x, y):
    drag(x, y, x, y, 1)


def press(key):
    USER.keybd_event(key, 0, 0, 0)
    time.sleep(0.05)
    USER.keybd_event(key, 0, 0x0002, 0)


def screen():
    return USER.GetSystemMetrics(0), USER.GetSystemMetrics(1)


def sized(width, height):
    """Gives the screen this size, if it can have it."""
    mode = ctypes.create_string_buffer(220)                 # DEVMODEW
    struct.pack_into('<H', mode, 68, 220)
    struct.pack_into('<I', mode, 72, 0x00080000 | 0x00100000)
    struct.pack_into('<II', mode, 172, width, height)
    USER.ChangeDisplaySettingsW(mode, 0)
    time.sleep(1)


class Shot:
    """What a part of the screen shows now."""

    def __init__(self, left, top, width, height):
        whole = USER.GetDC(None)
        part = GDI.CreateCompatibleDC(whole)
        bitmap = GDI.CreateCompatibleBitmap(whole, width, height)
        before = GDI.SelectObject(part, bitmap)
        GDI.BitBlt(part, 0, 0, width, height, whole, left, top, 0x00CC0020)
        GDI.SelectObject(part, before)
        head = ctypes.create_string_buffer(struct.pack('<IiiHHIIiiII', 40, width, -height, 1, 32, *[0] * 6), 64)
        bits = ctypes.create_string_buffer(4 * width * height)
        GDI.GetDIBits(part, bitmap, 0, height, bits, head, 0)
        GDI.DeleteObject(bitmap)
        GDI.DeleteDC(part)
        USER.ReleaseDC(None, whole)
        self.width, self.height, self.bits = width, height, bits.raw

    def differs(self, other):
        return self.bits != other.bits

    def png(self):
        lines = bytearray()
        for y in range(self.height):
            of = self.bits[4 * y * self.width:4 * (y + 1) * self.width]
            line = bytearray(3 * self.width)
            line[0::3], line[1::3], line[2::3] = of[2::4], of[1::4], of[0::4]
            lines += b'\0' + line

        def part(kind, data):
            return struct.pack('>I', len(data)) + kind + data + struct.pack('>I', zlib.crc32(kind + data))
        head = struct.pack('>IIBBBBB', self.width, self.height, 8, 2, 0, 0, 0)
        return b'\x89PNG\r\n\x1a\n' + part(b'IHDR', head) + part(b'IDAT', zlib.compress(lines)) + part(b'IEND', b'')
