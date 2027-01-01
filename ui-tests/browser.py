# Headless Firefox driven over WebDriver BiDi; shots go to ui-tests/out (git-ignored).
import asyncio, base64, json, shutil, subprocess, tempfile, os, websockets
S=os.path.dirname(os.path.abspath(__file__)); OUT=os.path.join(S,"out"); PORT=8917; URL=f"http://127.0.0.1:{PORT}/"
FIREFOX=os.environ.get("FIREFOX") or shutil.which("firefox") or "/usr/lib/firefox/firefox"
class FF:
    def __init__(s,light=False,port=9333): s.light=light; s.port=port; s.logs=[]; s.n=0; s.wait={}
    async def __aenter__(s):
        s.prof=tempfile.mkdtemp(prefix="mediathingy-ff-")
        open(s.prof+"/user.js","w").write(f'user_pref("layout.css.prefers-color-scheme.content-override",{1 if s.light else 0});user_pref("datareporting.policy.dataSubmissionEnabled",false);\n')
        s.p=subprocess.Popen([FIREFOX,"--headless","--no-remote",URL+"blank.html","--profile",s.prof,"--remote-debugging-port",str(s.port)],stdout=subprocess.DEVNULL,stderr=subprocess.DEVNULL)
        for _ in range(150):
            try: s.ws=await websockets.connect(f"ws://127.0.0.1:{s.port}/session",max_size=None); break
            except Exception: await asyncio.sleep(.2)
        s.r=asyncio.create_task(s.read())
        await s.cmd("session.new",capabilities={}); await s.cmd("session.subscribe",events=["log.entryAdded"])
        await asyncio.sleep(1.5); s.ctx=(await s.cmd("browsingContext.getTree"))["contexts"][0]["context"]
        return s
    async def read(s):
        async for m in s.ws:
            m=json.loads(m)
            if "id" in m and m["id"] in s.wait: s.wait.pop(m["id"]).set_result(m)
            elif m.get("method")=="log.entryAdded": s.logs.append(m["params"]["level"]+": "+str(m["params"]["text"]))
    async def cmd(s,method,**params):
        s.n+=1; f=s.wait[s.n]=asyncio.get_running_loop().create_future()
        await s.ws.send(json.dumps(dict(id=s.n,method=method,params=params)))
        m=await asyncio.wait_for(f,40)
        if m["type"]=="error": raise Exception(method+" "+m["message"])
        return m["result"]
    async def size(s,w,h,dpr=1): await s.cmd("browsingContext.setViewport",context=s.ctx,viewport=dict(width=w,height=h),devicePixelRatio=dpr)
    async def go(s,path=""): await s.cmd("browsingContext.navigate",context=s.ctx,url=URL+path,wait="complete"); await asyncio.sleep(.8)
    async def js(s,code):
        r=await s.cmd("script.evaluate",expression="(async()=>JSON.stringify(await(async()=>{"+code+"})()))()",target=dict(context=s.ctx),awaitPromise=True)
        if r["type"]=="exception": raise Exception(r["exceptionDetails"]["text"])
        return json.loads(r["result"].get("value","null"))
    async def back(s,d=-1): await s.cmd("browsingContext.traverseHistory",context=s.ctx,delta=d); await asyncio.sleep(.5)
    async def shot(s,name,kind="png",**k):
        r=await s.cmd("browsingContext.captureScreenshot",context=s.ctx,format=dict(type="image/"+kind,**k)); os.makedirs(OUT,exist_ok=True); open(f"{OUT}/{name}.{kind}","wb").write(base64.b64decode(r["data"]))
    async def key(s,*keys):
        a=[]
        for k in keys: a+=[dict(type="keyDown",value=k),dict(type="keyUp",value=k)]
        await s.cmd("input.performActions",context=s.ctx,actions=[dict(type="key",id="k",actions=a)]); await asyncio.sleep(.2)
    async def click(s,sel):
        x,y=await s.js(f"const r=document.querySelector({json.dumps(sel)}).getBoundingClientRect();return [Math.round(r.x+r.width/2),Math.round(r.y+r.height/2)]")
        await s.cmd("input.performActions",context=s.ctx,actions=[dict(type="pointer",id="m",actions=[dict(type="pointerMove",x=x,y=y),dict(type="pointerDown",button=0),dict(type="pointerUp",button=0)])]); await asyncio.sleep(.5)
    async def library(s,id): await s.click('#libraries summary'); await s.click(f'#libraries [value="{id}"]')
    async def tap(s,x,y,kind="touch"):
        await s.cmd("input.performActions",context=s.ctx,actions=[dict(type="pointer",id=kind,parameters=dict(pointerType=kind),actions=[dict(type="pointerMove",x=x,y=y),dict(type="pointerDown",button=0),dict(type="pointerUp",button=0)])]); await asyncio.sleep(.5)
    async def wheel(s,*steps,x=100,y=400,pause=.4):
        await s.cmd("input.performActions",context=s.ctx,actions=[dict(type="wheel",id="w",actions=[a for d in steps for a in(dict(type="scroll",x=x,y=y,deltaX=0,deltaY=d),dict(type="pause",duration=50))])]); await asyncio.sleep(pause)
    async def __aexit__(s,*a):
        s.r.cancel(); await s.ws.close(); s.p.terminate(); s.p.wait(20); shutil.rmtree(s.prof,ignore_errors=True)
