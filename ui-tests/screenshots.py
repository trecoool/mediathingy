# Draws the README's pictures into docs/images: python3 ui-tests/screenshots.py
# Real films, with the posters Wikipedia marks as free; they are kept in ui-tests/out/posters (git-ignored).
import asyncio, http.server, json, os, re, threading, time, urllib.parse, urllib.request
import browser
from browser import FF, PORT
from checks import *
from server import H
HERE=os.path.dirname(os.path.abspath(__file__)); IMAGES=os.path.join(HERE,"..","docs","images"); POSTERS=os.path.join(HERE,"out","posters")
TITLES=open(HERE+"/screenshots-titles.js").read()
# Article, when it is not the title alone.
ARTICLES={"Metropolis 1927":"Metropolis (1927 film)","The Kid 1921":"The Kid (1921 film)","The Phantom of the Opera 1925":"The Phantom of the Opera (1925 film)","The Lost World 1925":"The Lost World (1925 film)",
  "Wings 1927":"Wings (1927 film)","Detour 1945":"Detour (1945 film)","Charade 1963":"Charade (1963 film)","D.O.A. 1950":"D.O.A. (1949 film)","The Circus 1928":"The Circus (1928 film)","The Navigator 1924":"The Navigator (1924 film)",
  "The General 1926":"The General (1926 film)","The Freshman 1925":"The Freshman (1925 film)","The Thief of Bagdad 1924":"The Thief of Bagdad (1924 film)","The Mark of Zorro 1920":"The Mark of Zorro (1920 film)",
  "The Ten Commandments 1923":"The Ten Commandments (1923 film)","Ben-Hur: A Tale of the Christ 1925":"Ben-Hur: A Tale of the Christ (1925 film)","The Hunchback of Notre Dame 1923":"The Hunchback of Notre Dame (1923 film)","Flash Gordon 1936":"Flash Gordon (serial)"}
def get(url):
    for wait in(5,20,60,0):
        try: return urllib.request.urlopen(urllib.request.Request(url,headers={"User-Agent":"mediathingy-screenshots/1.0"}),timeout=60).read()
        except urllib.error.HTTPError as e:
            if e.code!=429 or not wait: raise
            time.sleep(wait)
def fetch():
    os.makedirs(POSTERS,exist_ok=True)
    names=[f"{t} {y}" for t,y in re.findall(r'\["([^"]+)", (\d{4})\]',TITLES)+re.findall(r'title: "([^"]+)", year: (\d{4})',TITLES)]
    path=lambda n: f"{POSTERS}/{n.replace(':','')}.jpg"
    want={ARTICLES.get(n,n[:-5]):n for n in names if not os.path.exists(path(n))}
    if not want: return
    q=dict(action="query",titles="|".join(want),prop="pageimages",piprop="thumbnail",pithumbsize=500,pilimit=50,pilicense="free",format="json")
    for p in json.loads(get("https://en.wikipedia.org/w/api.php?"+urllib.parse.urlencode(q)))["query"]["pages"].values():
        if "thumbnail" not in p: print("no free poster:",p["title"]); continue
        open(path(want[p["title"]]),"wb").write(get(p["thumbnail"]["source"])); time.sleep(1)
class Real(H):
    def do_GET(s):
        p=urllib.parse.unquote(s.path.split("?")[0]); t="text/javascript"
        if p=="/sample-titles.js": b=TITLES.encode()
        elif p=="/sample-art.js": b=b"export const art=id=>'poster/'+encodeURIComponent(id)"
        elif p=="/sample.js": b=re.sub(r'(id: "(films|series)".*?count: )\d+',r'\1counts.\2',open(H.UI+"/sample.js").read().replace("import { movie, show }","import { counts, movie, show }")).encode()
        elif p.startswith("/poster/"): b=open(f"{POSTERS}/{re.sub(r'[():]','',p.split('/')[-1])}.jpg","rb").read(); t="image/jpeg"
        else: return super().do_GET()
        s.send_response(200); s.send_header("Content-Type",t); s.send_header("Content-Length",str(len(b))); s.end_headers(); s.wfile.write(b)
JPEG=dict(kind="jpeg",quality=.88)
BADGE="document.querySelector('.card-state:not([hidden])')"
async def main():
  async with FF() as f:
    for w,h,dpr,name in((1280,800,1.5,"desktop"),(390,780,2,"library")):
      await f.size(w,h,dpr); await f.go(f"index.html?sample={name}#/films"); await until(f,BADGE); await asyncio.sleep(3); await f.shot(name,**JPEG)
    await f.go("index.html?sample=title#/series/"+urllib.parse.quote("series/Flash Gordon (1936)",safe="")); await until(f,"document.querySelector('.tick')")
    await press(f,"Get all","#title"); await until(f,"document.querySelector('.title-state').textContent.includes('received')"); await asyncio.sleep(6); await f.js("document.querySelector('.group').open=true;scrollTo(0,0)"); await asyncio.sleep(.5); await f.shot("title",**JPEG)
    await f.js("location.hash='#/:queue'"); await asyncio.sleep(1.5); await f.shot("queue",**JPEG)
if __name__=="__main__":
    fetch(); browser.OUT=IMAGES
    server=http.server.ThreadingHTTPServer(("127.0.0.1",PORT),Real); threading.Thread(target=server.serve_forever,daemon=True).start()
    asyncio.run(main())
