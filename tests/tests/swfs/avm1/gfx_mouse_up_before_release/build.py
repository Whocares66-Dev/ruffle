"""Builds test.swf from test.as: a one-frame SWF 8 movie, 200 by 200, whose frame's DoAction is test.as compiled by
FFDec (a JDK and FFDec's jar: FFDEC names the jar, else C:/Modding/ffdec_26.3.0/ffdec.jar).

    python build.py
"""
import os, shutil, struct, subprocess, sys, tempfile

here = os.path.dirname(os.path.abspath(__file__))
ffdec = os.environ.get("FFDEC", "C:/Modding/ffdec_26.3.0/ffdec.jar")


def tag(code, data):
    return struct.pack("<H", (code << 6) | 63) + struct.pack("<I", len(data)) + data


def rect(w, h):
    bits = "01111"  # 15 bits a field
    for v in (0, w * 20, 0, h * 20):
        bits += format(v, "015b")
    bits += "0" * (-len(bits) % 8)
    return bytes(int(bits[i:i + 8], 2) for i in range(0, len(bits), 8))


body = rect(200, 200) + bytes([0, 30, 1, 0])  # 30 frames a second, one frame
body += tag(9, b"\xff\xff\xff") + tag(12, b"\0") + tag(1, b"") + tag(0, b"")
base_swf = b"FWS" + bytes([8]) + struct.pack("<I", len(body) + 8) + body

work = tempfile.mkdtemp(prefix="gfx_test_")
try:
    base = os.path.join(work, "base.swf")
    with open(base, "wb") as f:
        f.write(base_swf)
    scripts = os.path.join(work, "scripts", "frame_1")
    os.makedirs(scripts)
    shutil.copy(os.path.join(here, "test.as"), os.path.join(scripts, "DoAction.as"))
    out = os.path.join(work, "out.swf")
    done = subprocess.run(["java", "-jar", ffdec, "-cli", "-importScript", base, out, os.path.join(work, "scripts")],
                          capture_output=True, text=True)
    sys.stdout.write(done.stdout + done.stderr)
    shutil.copy(out, os.path.join(here, "test.swf"))
    print("wrote test.swf")
finally:
    shutil.rmtree(work, ignore_errors=True)
