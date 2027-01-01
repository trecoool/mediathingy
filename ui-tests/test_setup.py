# First setup checks: three steps, back and forth, problems to solve, a place already used, first start.
import asyncio
from browser import FF
from checks import *
H="document.querySelector('#page h1').innerText"
def button(t): return f"[...document.querySelectorAll('#page button')].find(b=>b.offsetWidth&&b.innerText==='{t}')"
def box(v): return f"document.querySelector('#page [value={v}]')"
WHERE="document.querySelector('[aria-label$=\" the location\"]')"
STEP="[...document.querySelectorAll('#page > .steps > .steps')].filter(s=>s.offsetWidth).length+'|'+document.querySelector('.progress-box p').innerText+'|'+document.querySelectorAll('.progress .on').length"
STEPS=("Connect to Syncthing","Choose your media folder","What comes with every title")
async def step(f,k): return await f.js("return ["+H+","+STEP+",document.activeElement.innerText,scrollY]")==[STEPS[k],f"1|Step {k+1} of 3|{k+1}",STEPS[k],0]
async def connect(f):
    await f.js("document.querySelector('[type=password]').focus();document.querySelector('[type=password]').value='abc'"); await f.key("\uE007"); await asyncio.sleep(1.4)
async def main():
  async with FF() as f:
    await f.size(390,844,2)
    for blocked in(False,True):
      await f.go("index.html?sample="+("blocked" if blocked else "setup")); await asyncio.sleep(.6); ok("first start opens setup",await f.js("return location.hash+"+H)=="#/:settingsConnect to Syncthing")
      r=await text(f,"#page"); ok("only the first step","API key" in r and "Step 1 of 3" in r and "Save on this device" not in r and "Start" not in r and "Next" not in r,r)
      if not blocked:
        await f.shot("s-1"); await fit(f,"step 1"); await f.size(390,844,2); await f.js("document.querySelector('[type=password]').value='wrong'"); await press(f,"Connect","#page"); await asyncio.sleep(.8); ok("key refused, same step","refused" in await text(f,"#notice") and await f.js("return "+H)==STEPS[0]); await f.js("document.querySelector('#notice button').click()")
      await connect(f); r=await f.js("const k=document.querySelector('[type=password]');return [k.value,k.placeholder,k.autocomplete]"); ok("Enter connects, key cleared",r==["","Saved, leave empty to keep it","off"],r); ok("next step, heading focused",await step(f,1))
      r=await text(f,"#page"); ok("told that the whole folder has to be shared","has to share the whole folder" in r); ok("offer, place to choose","Shared by Living room" in r and "No location chosen yet" in r and "Unchecked libraries" not in r,r); ok("no next step yet",await f.js("return "+button("Next")+".disabled"))
      await f.js("document.querySelector('[type=radio]').click()"); await asyncio.sleep(.2); ok("a folder without a place is not enough",await f.js("return "+button("Next")+".disabled")); await f.click('[aria-label="Choose the location"]'); await asyncio.sleep(1.4); r=await text(f,"#page"); ok("place shown, focus kept","/storage/emulated/0/Media" in r and await f.js("return document.activeElement.ariaLabel")=="Change the location",r)
      if blocked:
        ok("blocked: told, no next step",await f.js("return "+button("Next")+".disabled") and "To solve first" in r); await f.shot("s-blocked"); await fit(f,"blocked"); await f.size(390,844,2); await press(f,"Check again","#page"); await asyncio.sleep(1)
        r=await f.js("return ["+button("Next")+".disabled,!document.querySelector('.blocking'),document.activeElement.innerText,document.querySelector('[type=radio]').checked]"); ok("solved: next step, choices and focus kept",r==[False,True,"Next",True],r); continue
      await f.shot("s-2"); await fit(f,"step 2"); await f.size(390,844,2)
      await press(f,"Next","#page"); r=await text(f,"#page"); ok("last step",await step(f,2) and "Descriptions" in r and "Videos only come when you pick them" in r and "same network" in r and "Unchecked libraries" not in r and "Main device" not in r,r); await f.shot("s-3"); await fit(f,"step 3"); await f.size(390,844,2)
      # back and forth
      n0=await f.js("return history.length"); await f.click("#page [value=banner]"); await press(f,"Back","#page"); r=await f.js("return [document.querySelector('[type=radio]').checked,"+WHERE+".closest('.panel').innerText.includes('/storage/emulated/0/Media'),"+button("Next")+".disabled]"); ok("back to the folder: choices kept",await step(f,1) and r==[True,True,False],r)
      await press(f,"Back","#page"); ok("back to the connection",await step(f,0)); await press(f,"Connect","#page"); await asyncio.sleep(1.2); r=await f.js("return "+WHERE+".closest('.panel').innerText"); ok("connected again with the saved key: folder and place kept",await step(f,1) and "/storage/emulated/0/Media" in r and await f.js("return document.querySelector('[type=radio]').checked"),r)
      await until(f,button("Next")+"&&!"+button("Next")+".disabled",5); await press(f,"Next","#page"); r=await f.js("return ["+box("poster")+".checked,"+box("banner")+".checked,history.length-"+str(n0)+"]"); ok("artwork kept, nothing added to the back button",r==[True,False,0],r)
      r=await f.js(SETUP); ok("nothing decided before Start",(r["ready"],r["place"],r["id"])==(False,"",""),r)
      await press(f,"Start","#page"); await asyncio.sleep(2); r=await text(f); ok("receiving, no error","Receiving the file list" in r and "not there yet" not in r and await f.js("return document.getElementById('page').hidden"),r.replace("\n"," ")); await f.shot("s-4"); r=await f.js(SETUP); ok("started with the choices",r["ready"] and r["place"]=="/storage/emulated/0/Media" and r["artwork"]=={"poster":True,"banner":False},r)
      ok("libraries arrive",await until(f,"document.querySelectorAll('.card').length",20)); await asyncio.sleep(3.5); ok("not an error",await f.js("return document.getElementById('notice').hidden")); ok("the others follow",await until(f,"document.querySelectorAll('#libraries .menu-items button').length===3",50)); ok("ticks after setup",await f.js("return (await import('/states.js')).known()!==null"))
    await f.go("index.html?sample=setup"); await asyncio.sleep(.5); await f.click(".back"); await asyncio.sleep(.4); r=await text(f,"#library"); ok("leave setup: way to come back","Set up" in r); await press(f,"Set up","#library"); await asyncio.sleep(.4); await f.back(); ok("and back again",await f.js("return !document.getElementById('library').hidden&&document.getElementById('page').hidden"))
    await f.go("index.html?sample=setup"); await connect(f); await f.js("document.querySelector('[type=radio]').click()"); await f.click('[aria-label="Choose the location"]'); await until(f,"!"+button("Next")+".disabled",5); await press(f,"Next","#page"); await press(f,"Start","#page"); await asyncio.sleep(.2); before=(await f.js(SETUP))["ready"]; await f.js("location.hash='#/:queue'"); await asyncio.sleep(2.5); r=[before,await f.js("return [location.hash,"+H+"]"),(await f.js(SETUP))["ready"]]; ok("setup left during Start: stays on the other page, folder started",r==[False,["#/:queue","Queue"],True],r)
    # main device, folder that can send, failures
    P="document.querySelector('[name=provider]')"
    await f.go("index.html?sample=setup,several,sends"); await connect(f); await f.js("document.querySelector('[type=radio]').click()"); await f.click('[aria-label="Choose the location"]'); await until(f,"!"+button("Next")+".disabled",5); await press(f,"Next","#page"); r=await text(f,"#page"); ok("several devices: asks which one","Choose your main device: several devices share this folder." in r and "Currently not set up this way" in r,r); await fit(f,"step 3 with everything"); await f.size(390,844,2)
    await press(f,"Start","#page"); await asyncio.sleep(2); ok("no start without it",not (await f.js(SETUP))["ready"] and not await f.js("return "+P+".checkValidity()")); await f.js(P+".value='OFFICE';"+P+".dispatchEvent(new Event('change'))"); await press(f,"Start","#page"); await asyncio.sleep(2); r=await f.js(SETUP); ok("started with it",r["ready"] and r["provider"]=="OFFICE",r)
    await f.go("index.html?sample=setup,fail-start"); await connect(f); await f.js("document.querySelector('[type=radio]').click()"); await f.click('[aria-label="Choose the location"]'); await until(f,"!"+button("Next")+".disabled",5); await press(f,"Next","#page"); await press(f,"Start","#page"); await asyncio.sleep(1.8); ok("fail-start: told, same step, button back","did not answer" in await text(f,"#notice") and await f.js("return ["+H+","+button("Start")+".ariaBusy]")==[STEPS[2],None])
    for call in("folders","plan"):
      await f.go("index.html?sample=setup,fail-"+call); await connect(f)
      if call=="plan": await f.js("document.querySelector('[type=radio]').click()"); await f.click('[aria-label="Choose the location"]'); await asyncio.sleep(1.4)
      r=await text(f,"#page"); ok("fail-"+call,"did not answer" in r and "Try again" in r and await f.js("return "+button("Next")+".disabled"),r)
    # place already used
    await f.size(360,640,2); await f.go("index.html?sample=setup,used"); await asyncio.sleep(.6); await connect(f); await f.js("document.querySelector('[type=radio]').click()"); await asyncio.sleep(.2)
    for how in("Cancel","Escape","Back"):
      await press(f,"Choose","#page"); ok("used place: asks",await until(f,"document.querySelector('dialog')",3)); r=await text(f,"dialog")
      if how=="Cancel": ok("dialog tells, Cancel focused","not empty" in r and "/storage/emulated/0/Media" in r and "overwritten" in r and "goes to the Queue" in r and await f.js("return document.activeElement.innerText")=="Cancel",r); q=await f.js(FIT); ok("dialog fit",q[0]<=0 and not q[1],q); await f.shot("u-dialog"); await press(f,"Cancel","dialog")
      elif how=="Escape": await f.key("\uE00C")
      else: await f.back()
      await asyncio.sleep(.6); r=await f.js("return [!document.querySelector('dialog'),location.hash,"+WHERE+".ariaLabel,"+button("Next")+".disabled,"+H+"]"); ok(how+": nothing taken",r==[True,"#/:settings","Choose the location",True,STEPS[1]] and "/storage/emulated/0/Media" not in await text(f,"#page"),r)
    await press(f,"Choose","#page"); await until(f,"document.querySelector('dialog')",3); await press(f,"Use this folder","dialog"); await asyncio.sleep(1.4); r=await text(f,"#page"); ok("accepted: place shown, next step","/storage/emulated/0/Media" in r and await f.js("return !"+button("Next")+".disabled")); await press(f,"Next","#page"); await press(f,"Start","#page"); await asyncio.sleep(2)
    # files that were there
    await f.js("location.hash='#/:queue'"); ok("queue before matching",await until(f,"document.querySelector('[role=tabpanel]:not([hidden]) .deletions li')",5)); await asyncio.sleep(.3); r=await text(f,PANEL); ok("told as being compared, not deleted",r.count("Not deleted. Checking if another device has it")==4 and "Living room" in r and "In 24 h" not in r,r); await f.shot("u-matching")
    BT="return [...document.querySelectorAll('[role=tabpanel]:not([hidden]) .selection button')].map(b=>b.innerText+(b.disabled?'-':''))"; await f.js("document.querySelector('.deletions input').click()"); r=await f.js(BT); ok("compared files: can't be kept, can be deleted",r==["Keep-","Delete after 24 h (1)","Delete now (1)"],r)
    await asyncio.sleep(8); await press(f,"Look again",PANEL); await asyncio.sleep(1.5); r=await text(f,PANEL); ok("queue after matching",r.count("In 24 h")==3 and "Checking" not in r and "Not deleted" not in r,r); await f.shot("u-queue"); await press(f,"Select all",PANEL); await asyncio.sleep(.2); await press(f,"Keep",PANEL); await asyncio.sleep(1.8); r=await f.js("return [...document.querySelectorAll('[role=tab]')].map(t=>t.innerText).slice(1)"); ok("kept, only copy left out",r==["To delete (1)","Kept (2)"] and "Only copy" in await text(f,PANEL+" .deletions"),r)
    await f.js("localStorage.clear()"); print([l for l in f.logs if '"core"' not in l])
run(main)
