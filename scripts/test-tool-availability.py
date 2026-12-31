"""Regression for missing executables, independent operations and recovery."""
from pathlib import Path
exec(Path(__file__).with_name('test-ui.py').read_text(encoding='utf-8').split('server=subprocess.Popen',1)[0])
init=init.replace("if(cmd==='load_settings')return settings;","if(cmd==='load_settings')return {...settings,tools:{...settings.tools,ffmpeg:'D:/missing/ffmpeg.exe',qaac:'D:/missing/qaac.exe'}};")
init=init.replace("if(cmd==='scan_folders'){", """if(cmd==='scan_folders'){
 if(window.__availabilityTest)return {root:args.root,tasks:[
 {input:'D:/root/0/copy.mp3',output:'D:/root/copy-new.mp3',folder:'0',name:'copy.mp3',delay:0,engine:'copy',warning:null},
 {input:'D:/root/-10/blocked.mp3',output:'D:/root/blocked-new.mp3',folder:'-10',name:'blocked.mp3',delay:-10,engine:'rawmp3',warning:null}],warnings:[]};""")
server=subprocess.Popen(["node",str(root/"node_modules/vite/bin/vite.js"),"preview","--host","127.0.0.1","--port","4188","--strictPort"],cwd=root,stdout=subprocess.DEVNULL,stderr=subprocess.DEVNULL)
try:
 for _ in range(80):
  try:urllib.request.urlopen("http://127.0.0.1:4188",timeout=1);break
  except Exception:time.sleep(.1)
 with sync_playwright() as p:
  browser=p.chromium.launch(executable_path=os.environ.get("CHROMIUM_PATH","/usr/bin/chromium"),headless=True,args=["--no-sandbox"])
  page=browser.new_page(viewport={"width":1450,"height":920})
  errors=[];page.on("pageerror",lambda e:errors.append(str(e)))
  page.add_init_script(init);page.goto("http://127.0.0.1:4188")
  expect(page.locator(".home-section-title")).to_contain_text("3 / 5 найдены")
  expect(page.get_by_role("button",name="Открыть: Audio Sync",exact=True)).to_contain_text("Недоступно")
  expect(page.get_by_role("button",name="Открыть: Кодирование аудио",exact=True)).to_contain_text("Частично доступно")
  expect(page.get_by_role("button",name="Открыть: Subtitle Sync",exact=True).locator(".shortcut-warning")).to_have_count(0)
  def nav(name):page.locator(".sidebar").get_by_role("button",name=name,exact=True).click()
  nav("Audio Sync");expect(page.locator(".tool-health")).to_contain_text("FFmpeg")
  expect(page.locator(".sync-tab-content")).to_have_count(0)
  nav("Пакетная задержка");page.evaluate("window.__availabilityTest=true")
  page.locator("#root").fill("D:/root")
  rows=page.locator(".delay-queue tbody tr");expect(rows).to_have_count(2)
  expect(rows.nth(0).locator("input")).to_be_checked()
  expect(rows.nth(1).locator("input")).to_be_disabled()
  expect(rows.nth(1)).to_contain_text("FFmpeg")
  expect(page.locator(".delay-queue .section-head").get_by_role("button",name="Запустить обработку")).to_be_enabled()
  nav("Настройки");page.locator("#ffmpeg").fill("D:/ffmpeg.exe")
  page.get_by_role("button",name="Проверить пути",exact=True).click()
  expect(page.locator(".check-feedback.warning")).to_contain_text("4 из 5")
  nav("Audio Sync");expect(page.locator(".sync-tab-content").first).to_be_visible()
  expect(page.locator(".tool-health")).to_have_count(0)
  nav("Subtitle Sync");expect(page.locator(".subtitle-queue")).to_be_visible()
  nav("MKV Merge");expect(page.locator("#mux-source-video")).to_be_visible()
  assert not errors,errors
  browser.close()
  print("PASS: missing-tool home/section warnings, copy allowed, blocked row, check and recovery")
finally:
 server.terminate();server.wait(timeout=10)
