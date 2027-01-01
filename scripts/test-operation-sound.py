"""Production UI regression: operation sound is once per long queue, not per file."""
from pathlib import Path
exec(Path(__file__).with_name('test-ui.py').read_text(encoding='utf8').split('server=subprocess.Popen',1)[0])
init=init.replace("if(cmd==='run_tool'){\n   await new Promise(r=>setTimeout(r,200));","if(cmd==='run_tool'){\n   await new Promise(r=>setTimeout(r,window.__runDelay??200));")
init=init.replace("if(cmd==='run_tool'){","if(cmd==='run_tool'){",1)
init+="""
window.__tones=[];
window.AudioContext=class{
 state='running';destination={};get currentTime(){return performance.now()/1000;}
 createOscillator(){return {frequency:{},connect(){},disconnect(){},start(){window.__tones.push(this.frequency.value);},stop(){}}}
 createGain(){return {gain:{setValueAtTime(){},linearRampToValueAtTime(){},exponentialRampToValueAtTime(){}},connect(){},disconnect(){}}}
};
"""
server=subprocess.Popen(["node",str(root/"node_modules/vite/bin/vite.js"),"preview","--host","127.0.0.1","--port","4193","--strictPort"],cwd=root,stdout=subprocess.DEVNULL,stderr=subprocess.DEVNULL)
try:
 for _ in range(80):
  try:urllib.request.urlopen("http://127.0.0.1:4193",timeout=1);break
  except Exception:time.sleep(.1)
 else:raise RuntimeError('preview unavailable')
 with sync_playwright() as p:
  browser=p.chromium.launch(executable_path=os.environ.get("CHROMIUM_PATH","/usr/bin/chromium"),headless=True,args=["--no-sandbox","--disable-background-networking","--proxy-server=http://127.0.0.1:9","--proxy-bypass-list=127.0.0.1;localhost"])
  page=browser.new_page(viewport={"width":1450,"height":920})
  errors=[];page.on("pageerror",lambda e:errors.append(str(e)))
  page.add_init_script(init);page.goto("http://127.0.0.1:4193")
  page.locator(".sidebar").get_by_role("button",name="Кодирование видео",exact=True).click()
  source=page.get_by_role('textbox',name='Источник',exact=True)
  source.fill('D:/video')
  run=page.locator('.generic-queue .section-head').get_by_role('button',name='Запустить',exact=True)
  expect(run).to_be_enabled()
  assert page.evaluate('window.__tones')==[]
  page.evaluate('window.__runDelay=3600')
  run.click()
  page.wait_for_function('window.__tones.length===1',timeout=5000)
  assert page.evaluate('window.__tones')==[560]
  page.wait_for_function('window.__tones.length===3',timeout=5000)
  assert page.evaluate('window.__tones')==[560,740,990]
  expect(page.locator('.app-toast')).to_contain_text('Обработка завершена')
  source.fill('D:/other-video')
  expect(run).to_be_enabled()
  page.evaluate('window.__runDelay=80')
  run.click()
  page.wait_for_function('window.__tones.length===5',timeout=5000)
  page.wait_for_timeout(3100)
  assert page.evaluate('window.__tones')==[560,740,990,740,990]
  assert not errors,errors
  browser.close()
  print('PASS: user Start click, slow multi-file queue gets single start cue, quick queue only completion, source scanning silent')
finally:
 server.terminate();server.wait(timeout=10)
