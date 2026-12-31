"""Regression for neutral brand, staggered transitions and original BAT downloads."""
from pathlib import Path
exec(Path(__file__).with_name('test-ui.py').read_text(encoding='utf-8').split('server=subprocess.Popen',1)[0])
server=subprocess.Popen(["node",str(root/"node_modules/vite/bin/vite.js"),"preview","--host","127.0.0.1","--port","4189","--strictPort"],cwd=root,stdout=subprocess.DEVNULL,stderr=subprocess.DEVNULL)
try:
 for _ in range(80):
  try:urllib.request.urlopen("http://127.0.0.1:4189",timeout=1);break
  except Exception:time.sleep(.1)
 with sync_playwright() as p:
  browser=p.chromium.launch(executable_path=os.environ.get("CHROMIUM_PATH","/tmp/chromium"),headless=True,args=["--no-sandbox"])
  page=browser.new_page(viewport={"width":1450,"height":1080})
  page.add_init_script(init+"""
   window.animationsStarted=[];
   const nativeAnimate=Element.prototype.animate;
   Element.prototype.animate=function(frames,options){
    if(this.closest('.content'))window.animationsStarted.push({label:this.className,delay:options.delay,duration:options.duration,fill:options.fill});
    return nativeAnimate.call(this,frames,options);
   };
  """)
  page.goto("http://127.0.0.1:4189")
  nav=page.locator(".sidebar")
  expect(page.locator(".setup-trigger")).to_be_enabled()
  brand=nav.get_by_role("button",name="Главная")
  expect(brand).to_have_attribute("aria-current","page")
  assert "active" not in brand.get_attribute("class").split()
  def go(name):
   nav.get_by_role("button",name=name,exact=True).click()
   expect(page.locator(".content .heading h1")).to_be_visible()
  page.evaluate("window.animationsStarted=[]")
  go("Пакетная задержка")
  page.wait_for_timeout(40)
  delays=page.evaluate("window.animationsStarted.map(x=>x.delay)")
  assert len(delays)>2 and max(delays)>0 and max(delays)<=184 and delays==sorted(delays),delays
  assert page.evaluate("window.animationsStarted.every(x=>x.duration===260&&x.fill==='backwards')")
  # Click while blocks are still fading, then switch to another lazy module.
  nav.get_by_role("button",name="Настройки",exact=True).click()
  expect(page.get_by_role("tab",name="Общее")).to_be_visible()
  page.get_by_role("button",name="Сохранить настройки",exact=True).click()
  expect(page.locator(".app-toast").filter(has_text="Настройки сохранены")).to_be_visible()
  expect(page.locator(".settings-save [role=status]")).to_have_count(0)
  def download(source):
   page.evaluate("(name)=>window.__nextDialog='D:/'+name",source)
   previous=page.evaluate("window.__requests.filter(r=>r.cmd==='save_original_bat').length")
   page.get_by_role("button",name="Скачать BAT",exact=True).click()
   page.wait_for_function("(n)=>window.__requests.filter(r=>r.cmd==='save_original_bat').length>n",arg=previous)
   expect(page.locator(".app-toast").filter(has_text="BAT сохранён").first).to_be_visible()
   payload=page.evaluate("window.__requests.filter(r=>r.cmd==='save_original_bat').at(-1).args")
   assert bytes(payload["bytes"]) == (root/"src/bat"/source).read_bytes(),source
   expect(page.locator(".script-action small")).to_have_count(0)
  go("Пакетная задержка")
  download("batch_delay.bat")
  page.get_by_role("button",name="Задержка вручную",exact=True).click()
  download("manual_delay.bat")
  go("Кодирование аудио")
  download("remux_container.bat")
  page.get_by_role("combobox",name="Формат результата").click()
  page.get_by_role("option",name="AAC · FFmpeg",exact=True).click()
  download("convert_audio.bat")
  go("Другие операции")
  page.get_by_role("button",name="Удаление аудио",exact=True).click()
  download("remove_audio.bat")
  page.evaluate("localStorage.setItem('dub-tab-motion','off');window.animationsStarted=[]")
  go("Настройки")
  page.wait_for_timeout(100)
  assert page.evaluate("window.animationsStarted.length")==0
  brand.click()
  expect(brand).to_have_attribute("aria-current","page")
  assert "active" not in brand.get_attribute("class").split()
  browser.close()
  print("PASS: neutral logo, staggered navigation, immediate clicks, toast-only feedback, exact original BAT bytes, consolidated standalone exports, animation preference")
finally:
 server.terminate();server.wait(timeout=10)
