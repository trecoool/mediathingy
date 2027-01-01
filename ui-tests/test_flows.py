# Flow checks: ticks, trouble, arriving libraries, accent contrast.
import asyncio
from browser import FF
from checks import *
STATE="document.querySelector('.title-state').textContent"
async def main():
  async with FF() as f:
    await f.size(390,844,2)
    # grid
    await f.go("index.html?sample=x#/films"); await until(f,"document.querySelector('.card-state:not([hidden])')")
    ok("badges in grid, label read",await f.js("const b=[...document.querySelectorAll('.card-state:not([hidden])')];return b.length&&b.every(b=>b.previousElementSibling.getAttribute('aria-label').match(/On this device|received|Waiting/))")); await f.shot("n-grid")
    ok("badge is no control",await f.js("return !document.querySelector('.card button')"))
    await f.js("scrollTo(0,20000)"); await asyncio.sleep(.3); r=await f.js("""document.querySelectorAll('.card').forEach(c=>{c.keep=1;c.querySelector('img')&&(c.querySelector('img').keep=1)});const {tick}=await import('/states.js');const c=[...document.querySelectorAll('.card')].find(c=>c.querySelector('.card-state').hidden&&c.querySelector('img'));const {backend}=await import('/backend.js');const d=await backend.item(c.dataset.id);const p=tick([{kind:'v',path:d.id}]);await p;return [c.keep,c.querySelector('img')?.keep,c.querySelector('.card-state').offsetWidth&&c.querySelector('.card-state').dataset.state,c.dataset.id]""")
    ok("paint keeps card and poster",r[:3]==[1,1,"waiting"],r)
    sel=f"document.querySelector('[data-id='+CSS.escape({J(r[3])}).replace(/^/,'\"').replace(/$/,'\"').replaceAll('\\\\\\\\','')+']')"
    card=f"[...document.querySelectorAll('.card')].find(c=>c.dataset.id==={J(r[3])}).querySelector('.card-state').dataset.state"
    ok("grid follows: loading",await until(f,card+"==='loading'&&"+card.replace(".dataset.state",".offsetWidth"),8)); ok("grid follows: here",await until(f,card+"==='here'&&"+card.replace(".dataset.state",".offsetWidth"),12))
    # single video
    await title(f,"x","films","videos.length===1&&!mark&&d.poster&&d.groups.length===1")
    b=await f.js("return [...document.querySelectorAll('.title-ticks button')].filter(b=>b.offsetWidth).map(b=>b.innerText)"); z=b[0].split(" · ")[-1]; ok("single: Get with size, no other control",len(b)==1 and b[0].startswith("Get · ") and not await f.js("return document.querySelector('.tick,.play')"),b)
    ok("free space",'free on this device' in await text(f,".title-ticks")); await f.shot("n-none")
    await press(f,"Get","#title"); ok("waiting at once, focus kept",await f.js("return ["+STATE+",document.activeElement.innerText]")==["Waiting","Cancel"]); await f.shot("n-waiting")
    ok("loading",await until(f,STATE+".includes('received')")); await f.shot("n-loading")
    ok("here",await until(f,STATE+"==='On this device'")); b=await f.js("return [...document.querySelectorAll('.title-ticks button')].filter(b=>b.offsetWidth).map(b=>b.innerText)"); ok("play and remove",b==["Play","Remove"],b); await f.shot("n-here")
    ok("focus kept after states",await f.js("return document.activeElement.innerText")=="Remove")
    await press(f,"Remove","#title"); ok("removed at once, told, focus on Get",await until(f,STATE+"===''&&document.activeElement.innerText.startsWith('Get')",3) and f"2 files, {z} will be deleted in 24 h." in await text(f,"#notice") and await f.js("return !document.querySelector('dialog')"),await text(f,"#notice")); await f.shot("n-removed")
    await press(f,"Get","#title"); await asyncio.sleep(.4); ok("ticked again: still here",await f.js("return "+STATE)=="On this device"); await press(f,"Remove","#title"); await asyncio.sleep(1); await f.js("document.querySelector('#notice button').click()")
    await title(f,"x","films","videos.length===2&&!mark")
    await press(f,"Get","#title"); await press(f,"Cancel","#title"); ok("cancel: nothing to delete, no message",await until(f,STATE+"===''",3) and await f.js("return document.getElementById('notice').hidden"))
    await press(f,"Get","#title"); await f.js("window.S=document.querySelector('.title-ticks')"); await f.back(); await asyncio.sleep(.3); ok("back to grid",await f.js("return !document.getElementById('library').hidden"))
    # loose video
    await title(f,"x","films","main[0].path===videos[0].path&&!mark"); await press(f,"Get","#title"); ok("loose video",await until(f,STATE+"==='Waiting'",3))
    # show
    await title(f,"x","series","!mark&&main.length>2&&d.groups.some(g=>g.extra)&&d.poster")
    r=await f.js("return [document.querySelector('.title-ticks button.main').innerText,document.querySelectorAll('.tick').length,document.querySelectorAll('.group').length]"); ok("Get all, one box per group",r[0].startswith("Get all") and r[1]==r[2],r)
    await f.js("document.querySelector('.group').open=true"); await asyncio.sleep(.3); await f.js("document.querySelector('.row .tick').id='one'"); await f.js("document.getElementById('one').focus()"); await f.key(" "); await asyncio.sleep(.4)
    A="[...document.querySelectorAll('.tick')].map(t=>t.getAttribute('aria-checked'))"
    r=await f.js("return ["+A+".slice(0,3),document.querySelector('.group-slot > .row-state .tick').getAttribute('aria-checked'),"+STATE+",document.activeElement.id,document.querySelector('.title-ticks button.main').innerText]"); ok("one video by keyboard: mixed group, focus kept",r[1]=="mixed" and r[2].startswith("Waiting, 1 of") and r[3]=="one" and r[4].startswith("Get the rest"),r)
    await asyncio.sleep(3.5); await f.shot("n-show-loading"); ok("play on row when here",await until(f,"document.querySelector('.row .play')?.offsetWidth")); await f.shot("n-show")
    await f.js("document.querySelector('.group-slot > .row-state .tick').click()"); await asyncio.sleep(.5); ok("mixed group -> whole",await f.js("return document.querySelector('.group-slot > .row-state .tick').getAttribute('aria-checked')")=="true")
    await f.js("document.querySelector('#one').click()"); await asyncio.sleep(1); r=await f.js("return [document.querySelector('.group-slot > .row-state .tick').getAttribute('aria-checked'),document.getElementById('one').getAttribute('aria-checked')]"); ok("untick one inside ticked group",r==["mixed","false"],r)
    await f.js("const x=[...document.querySelectorAll('section')].filter(s=>s.querySelector('.tick')).at(-1);x.querySelector('.tick').click()"); await asyncio.sleep(.5); r=await f.js("return "+STATE+"+'|'+[...document.querySelectorAll('section')].filter(s=>s.querySelector('.tick')).at(-1).querySelector('.tick').getAttribute('aria-checked')"); ok("extras apart from title",r.endswith("|true") and not r.startswith("Waiting, 1 "),r)
    # races and polling
    await f.go("index.html?sample=x#/films"); await asyncio.sleep(.5)
    r=await f.js("""const {backend}=await import('/backend.js');const S=await import('/states.js');const real=backend.states;let now=0,max=0,calls=0;const d=(await backend.library('films')).find(r=>!S.known().titles[r.id]);const detail=await backend.item(d.id);
      backend.states=async()=>{calls++;max=Math.max(max,++now);const a=await real();await new Promise(r=>setTimeout(r,1500));now--;return a};
      document.dispatchEvent(new Event('visibilitychange'));document.dispatchEvent(new Event('visibilitychange'));await new Promise(r=>setTimeout(r,100));await S.tick([{kind:'v',path:detail.groups[0].path}]);const one=!!S.known().titles[d.id];await new Promise(r=>setTimeout(r,1700));const two=!!S.known().titles[d.id];
      const c=calls;Object.defineProperty(document,'hidden',{value:true,configurable:true});document.dispatchEvent(new Event('visibilitychange'));await new Promise(r=>setTimeout(r,5500));const quiet=calls;delete document.hidden;document.dispatchEvent(new Event('visibilitychange'));await new Promise(r=>setTimeout(r,50));return [one,two,max,c,quiet,calls]""")
    ok("old answer ignored, one call at a time, silent when hidden, at once when back",r[0] and r[1] and r[2]==1 and r[4]<=r[3]+1 and r[5]==r[4]+1,r)
    # trouble
    await title(f,"full","films","videos.length===1&&!mark"); await press(f,"Get","#title"); await asyncio.sleep(.3); r=await f.js("return [document.getElementById('notice').innerText,"+STATE+",document.activeElement.innerText]"); ok("refused: message, nothing ticked",r[0].startswith("Not enough space") and r[1]=="" and r[2].startswith("Get"),r); await f.shot("n-full")
    for call,label in(("untick","Remove"),("open","Play")):
      await title(f,"fail-"+call,"films","mark?.state==='here'&&videos.length===1"); await press(f,label,"#title"); await asyncio.sleep(.8); ok("fail-"+call,"did not answer" in await text(f,"#notice") and await f.js("return "+STATE)=="On this device")
    await title(f,"stopped","films","videos.length===1&&!mark"); await press(f,"Get","#title"); await asyncio.sleep(3.5); r=await text(f,".title-ticks"); ok("stopped","Waiting" in r and "Syncthing is stopped" in r,r); await f.shot("n-stopped"); await f.back(); await asyncio.sleep(.3); ok("stopped in grid","Syncthing is stopped" in await text(f,"#problem")); await f.shot("n-stopped-grid")
    await f.go("index.html?sample=fail-states#/films"); await asyncio.sleep(.5); await f.js("document.querySelector('.card a').click()"); await asyncio.sleep(.5); ok("fail-states: told, no control","Can't tell" in await text(f,".title-ticks") and await f.js("return ![...document.querySelectorAll('.title-ticks button')].some(b=>b.offsetWidth)"))
    # libraries still arriving
    A="(document.querySelector('#arriving')?.innerText??'')"; FAST="const s=setTimeout;window.setTimeout=(f,ms,...a)=>s(f,ms>=20000?ms/40:ms,...a);const {backend:b}=await import('/backend.js');const r=b.refresh;window.looks=0;b.refresh=()=>{looks++;return r()};"
    await f.size(390,844,2); await f.go("index.html?sample=arriving"); ok("arriving: told without any library",await until(f,A+".startsWith('3 libraries still arriving: Films, Series')",5)); r=await text(f); ok("with the page telling to wait","No libraries yet" in r and "Receiving" in r); ok("the bar goes on",await until(f,BAR,3)); await f.shot("v-none")
    ok("arriving: no live region",await f.js("return !document.querySelector('#arriving').closest('[role=status],[aria-live]')"))
    ok("comes by itself, line follows",await until(f,"document.querySelectorAll('.card').length&&"+A+".startsWith('2 libraries still arriving: Series')",25),await text(f,"#arriving")); await f.js(FAST); await f.shot("v-some")
    await f.js("scrollTo(0,9000)"); await asyncio.sleep(.4); V="const h=document.querySelector('.head').getBoundingClientRect().bottom;const c=[...document.querySelectorAll('.card')].find(c=>c.getBoundingClientRect().top>h);return [c.dataset.id,Math.round(c.getBoundingClientRect().top)]"; a=await f.js(V)
    ok("one left",await until(f,A+"==='1 library still arriving: Short films'",45),await text(f,"#arriving")); ok("disappears",await until(f,"!document.querySelector('#arriving').offsetHeight&&document.querySelectorAll('#libraries .menu-items button').length===3",45)); ok("nothing moved on screen",await f.js(V)==a,(a,await f.js(V)))
    ok("the bar ends with them",await until(f,"!"+BAR,25)); n1=await f.js("return looks"); await asyncio.sleep(3); n2=await f.js("return looks"); ok("one more look, then stops",n2-n1<=1 and await f.js("const n=looks;await new Promise(r=>setTimeout(r,3000));return looks===n"),(n1,n2))
    await f.go("index.html?sample=partial"); await until(f,A,5); await f.js(FAST); ok("no hint at once, the bar goes on between the checks","part of the library" not in await text(f,"#arriving") and await until(f,BAR,3)); ok("keeps looking, then a hint",await until(f,A+".includes('may share only a part')",40) and await f.js("return looks>=5"),await text(f,"#arriving")); n1=await f.js("return looks"); await asyncio.sleep(5); ok("less often",(await f.js("return looks"))-n1<=1); ok("stuck: no bar",await until(f,"!"+BAR,3)); await asyncio.sleep(1); ok("and none later",not await f.js("return "+BAR))
    ok("no notice, no raw text",await f.js("return document.getElementById('notice').hidden") and "child" not in await text(f)); await f.shot("v-hint"); await f.size(1366,768); await f.shot("v-hint-1366")
    await f.size(390,844,2); await f.go("index.html?sample=reading,stopped#/films"); ok("reading told",await until(f,"/^Reading Films: [\\d,]+ of 1,744$/.test("+A+")",8),await text(f,"#arriving")); await f.shot("v-reading"); a=await text(f,"#arriving"); ok("goes on",await until(f,A+"!=="+J(a)+"&&"+A,6)); ok("reading ends",await until(f,"!"+A,15))
    await f.go("index.html?sample=reading,partial"); await until(f,A+".includes('still')",16); await f.js("scrollTo(0,0)"); await pull(f); ok("both told",await until(f,A+".includes('Reading')&&"+A+".includes('still arriving')",8),await text(f,"#arriving"))
    for w,h in SIZES: await f.size(w,h,2); await asyncio.sleep(.2); q=await f.js(FIT); ok(f"arriving fit {w}",q[0]<=0 and not q[1],q); await f.shot(f"v-both-{w}")
    await f.size(390,844,2); await f.go("index.html?sample=problems#/films"); await until(f,"!document.getElementById('notice').hidden",5); r=await text(f,"#notice p"); ok("problems short",r.startswith("Syncthing: Films") and r.endswith("(and 2 other problems)") and len(r)<200,r); await f.shot("v-problems")
    # bar while something is fetched
    await f.go("index.html?sample=reading#/films"); ok("during a check: shown",await until(f,BAR,3)); H="return document.querySelector('.head').offsetHeight"; h=await f.js(H); await f.js("scrollTo(0,5000)"); await asyncio.sleep(.3); r=await f.js("const b=document.getElementById('fetching').getBoundingClientRect(),h=document.querySelector('.head').getBoundingClientRect();return [b.bottom===h.bottom,b.width===innerWidth,b.bottom>0,b.height,document.documentElement.scrollWidth<=innerWidth]"); ok("at the edge of the header, still in sight",r==[True,True,True,3,True],r); await f.shot("v-bar")
    ok("then gone, nothing moved",await until(f,"!"+BAR,14) and await f.js(H)==h)
    await f.go("index.html?sample=empty"); ok("no library yet: shown",await until(f,BAR,3)); await f.go("index.html?sample=partial,stopped"); await asyncio.sleep(3.5); ok("Syncthing stopped: nothing is coming",not await f.js("return "+BAR) and "still arriving" in await text(f,"#arriving"))
    await f.go("index.html?sample=fail-refresh#/films"); await asyncio.sleep(1.5); ok("a check that fails: no bar left",not await f.js("return "+BAR))
    # fit of title page
    for w,h in SIZES:
      await f.size(w,h,2); await title(f,"x","series","mark&&main.length>1&&mark.ticked<mark.of"); await f.js("document.querySelectorAll('.group').forEach(d=>d.open=true)"); await asyncio.sleep(.3); r=await f.js(FIT); ok(f"title fit {w}",r[0]<=0 and not r[1],r); await f.shot(f"n-title-{w}");
    # paused folder
    LINE="document.querySelector('#page .trouble')"
    for page in("settings","queue"):
      await f.go("index.html?sample=paused,"+page+"#/:"+page); await asyncio.sleep(1.6); r=await f.js("return "+LINE+".innerText"); ok("paused in "+page,"paused in Syncthing" in r and "Resume" in r,r); r=await f.js(FIT); ok("paused fit",r[0]<=0 and not r[1],r)
      if page=="settings": await f.shot("n-paused")
      await f.js(LINE+".querySelector('button').focus()"); await asyncio.sleep(3.5); ok("focus kept on Resume",await f.js("return document.activeElement.innerText")=="Resume")
      await press(f,"Resume","#page"); ok("resumed, line gone",await until(f,"!"+LINE+".childNodes.length",4))
    await f.go("index.html?sample=paused#/films"); await asyncio.sleep(1); ok("paused above the grid","Resume" in await text(f,"#problem")); await press(f,"Resume","#problem"); ok("resumed from the grid",await until(f,"!document.getElementById('problem').childNodes.length&&!document.getElementById('problem').offsetHeight",4))
    await f.go("index.html?sample=paused,fail-resume#/films"); await asyncio.sleep(1); await press(f,"Resume","#problem"); await asyncio.sleep(.5); ok("fail-resume","did not answer" in await text(f,"#notice") and "Resume" in await text(f,"#problem"))
    await f.go("index.html?sample=x#/films"); await asyncio.sleep(1); ok("not paused: no button","Resume" not in await text(f))
    await f.go("index.html"); await f.js("localStorage.clear()"); print([l for l in f.logs if '"core"' not in l])
  CON="""document.querySelector('[aria-label="Change the connection"]')?.click();const L=c=>{const v=c.match(/[\\d.]+/g).slice(0,3).map(v=>(v/=255)<=.04045?v/12.92:((v+.055)/1.055)**2.4);return .2126*v[0]+.7152*v[1]+.0722*v[2]},K=(a,b)=>{const[x,y]=[L(a),L(b)].sort((p,q)=>p-q);return +((y+.05)/(x+.05)).toFixed(2)};const b=getComputedStyle(document.querySelector('.button.main')),g=getComputedStyle(document.documentElement).backgroundColor;return [K(b.backgroundColor,g),K(b.color,b.backgroundColor)]"""
  for light in(False,True):
    async with FF(light) as f:
      await f.size(390,844,2)
      for c in("#ffffff","#000000","#000080","#ffff00","#7f7f7f","#ff0000"):
        await f.go("index.html?sample=x#/:settings"); await asyncio.sleep(.8); await f.js(f"const i=document.querySelector('[type=color]');i.value='{c}';i.dispatchEvent(new Event('input'))")
        a=await f.js(CON); await f.js("location.reload()"); await asyncio.sleep(1.8); r=await f.js(CON); ok(f"accent {c} {'light' if light else 'dark'}",min(r)>=4.5 and a==r,r)
      await f.shot("n-accent-"+("light" if light else "dark"))
      await f.js("document.querySelector('.swatches button').click()"); ok("default colour back",await f.js("return localStorage.getItem('accent')===null&&document.documentElement.style.length===0"))
      for color in("","#f0b246","#9b86e6","#101010","#ffffff"):
        await f.js(f"(await import('/accent.js')).setAccent({J(color)})"); r=await f.js("const c=document.createElement('canvas').getContext('2d',{willReadFrequently:true}),l=v=>{c.fillStyle=getComputedStyle(document.documentElement).getPropertyValue(v);c.fillRect(0,0,1,1);const [r,g,b]=[...c.getImageData(0,0,1,1).data].map(x=>(x/=255)<=.04045?x/12.92:((x+.055)/1.055)**2.4);return .2126*r+.7152*g+.0722*b+.05};const k=(a,b)=>Math.max(l(a)/l(b),l(b)/l(a));return [k('--accent','--on-accent'),k('--accent','--panel')]"); ok("button readable, accent "+(color or "default"),min(r)>=4.4,r)
      await f.js("(await import('/accent.js')).setAccent('')")
      if light:
        for w,h in((390,844),(1366,768)):
          await f.size(w,h); await f.go("index.html?sample=x#/films"); await asyncio.sleep(.6); await f.shot(f"l-grid-{w}"); await title(f,"x","series","mark&&main.length>1&&mark.ticked<mark.of"); await f.js("document.querySelector('.group').open=true"); await asyncio.sleep(.3); await f.shot(f"l-title-{w}"); await f.go("index.html?sample=x#/:queue"); await asyncio.sleep(1.4); await f.shot(f"l-queue-{w}")
        await f.go("index.html?sample=x#/:settings"); await asyncio.sleep(1.5); await f.shot("l-settings")
      else:
        await f.size(1366,768); await f.go("index.html?sample=x#/films"); await asyncio.sleep(.6); await f.shot("d-grid-1366")
      print([l for l in f.logs if '"core"' not in l])
run(main)
