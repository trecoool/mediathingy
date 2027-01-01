# Starts the page server, runs every test file, stops the server; exit code 1 on any failure.
import os, subprocess, sys, time, socket
from browser import PORT
H=os.path.dirname(os.path.abspath(__file__))
srv=subprocess.Popen([sys.executable,"server.py"],cwd=H)
try:
    for _ in range(50):
        try: socket.create_connection(("127.0.0.1",PORT),.2).close(); break
        except OSError: time.sleep(.1)
    bad=[t for t in("test_browsing.py","test_library.py","test_swipe.py","test_scrolling.py","test_flows.py","test_settings.py","test_setup.py","test_queue.py") if subprocess.run([sys.executable,t],cwd=H).returncode]
finally:
    srv.terminate(); srv.wait()
print("FAILED: "+", ".join(bad) if bad else "all passed")
sys.exit(1 if bad else 0)
