# Serves ui/ on localhost with the app's CSP; tauri.html adds a fake Tauri bridge.
import http.server, json, os
from browser import PORT
UI=os.path.join(os.path.dirname(os.path.abspath(__file__)),"..","ui")
CSP=json.load(open(UI+"/../src-tauri/tauri.conf.json"))["app"]["security"]["csp"]
FAKE="""window.__TAURI__={core:{convertFileSrc:(p,s)=>`http://${s}.localhost/${encodeURIComponent(p)}`,invoke:c=>Promise.reject(`Command ${c} not found`)}}"""
class H(http.server.SimpleHTTPRequestHandler):
    UI=UI
    def __init__(s,*a): super().__init__(*a,directory=UI)
    def end_headers(s):
        s.send_header("Content-Security-Policy",CSP); s.send_header("Cache-Control","no-store"); super().end_headers()
    def do_GET(s):
        if s.path.startswith("/tauri.html"): b=open(UI+"/index.html").read().replace("<script ",'<script src="fake.js"></script><script ',1).encode(); t="text/html"
        elif s.path=="/blank.html": b=b"<!doctype html><title>Blank</title>"; t="text/html"
        elif s.path=="/fake.js": b=FAKE.encode(); t="text/javascript"
        else: return super().do_GET()
        s.send_response(200); s.send_header("Content-Type",t); s.send_header("Content-Length",str(len(b))); s.end_headers(); s.wfile.write(b)
    def log_message(s,f,*a):
        if " 404 " in f%a and "favicon" not in f%a: print(f%a,flush=True)
if __name__=="__main__": http.server.ThreadingHTTPServer(("127.0.0.1",PORT),H).serve_forever()
