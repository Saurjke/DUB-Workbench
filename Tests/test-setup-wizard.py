"""First-run and repeatable setup wizard regression using mocked Tauri IPC."""
from pathlib import Path
exec(Path(__file__).with_name('test-ui.py').read_text(encoding='utf-8').split('server=subprocess.Popen',1)[0])
init=init.replace("localStorage.setItem('dub-setup-state','complete');","")
init=init.replace("if(cmd==='save_settings'||", """if(cmd==='save_settings'){
 if(window.__failSave)throw Error('Test save failure');
 localStorage.setItem('mock-native-settings',JSON.stringify(args.settings));return null;
 }
 if(cmd==='save_settings'||""").replace("if(cmd==='load_settings')return settings;","if(cmd==='load_settings')return JSON.parse(localStorage.getItem('mock-native-settings')||'null')||settings;")
server=subprocess.Popen(["node",str(root/"node_modules/vite/bin/vite.js"),"preview","--host","127.0.0.1","--port","4187","--strictPort"],cwd=root,stdout=subprocess.DEVNULL,stderr=subprocess.DEVNULL)
try:
 for _ in range(80):
  try:urllib.request.urlopen("http://127.0.0.1:4187",timeout=1);break
  except Exception:time.sleep(.1)
 with sync_playwright() as p:
  browser=p.chromium.launch(executable_path=os.environ.get("CHROMIUM_PATH","/usr/bin/chromium"),headless=True,args=["--no-sandbox"])
  page=browser.new_page(viewport={"width":930,"height":620});errors=[]
  page.on("pageerror",lambda e:errors.append(str(e)))
  page.add_init_script(init);page.goto("http://127.0.0.1:4187")
  modal=page.locator("dialog.setup-dialog")
  expect(modal).to_be_visible()
  expect(modal.get_by_role("heading",name="Добро пожаловать в DUB Workbench!")).to_be_visible()
  modal.get_by_role("button",name="Продолжить настройки").click()
  expect(modal.get_by_role("heading",name="Внешние утилиты")).to_be_visible()
  path=modal.locator("#setup-ffmpeg")
  expect(path).to_be_enabled()
  old=path.input_value()
  path.fill("D:/missing/ffmpeg.exe")
  modal.get_by_role("button",name="Проверить пути").click()
  expect(modal.locator(".setup-tool-status").nth(1)).to_contain_text("Не найден")
  modal.get_by_role("button",name="Отмена").click()
  expect(modal).to_have_count(0)
  assert page.evaluate("window.__requests.filter(r=>r.cmd==='save_settings').length")==0
  trigger=page.get_by_role("button",name="Мастер настройки",exact=True)
  trigger.click()
  modal.get_by_role("button",name="Продолжить настройки").click()
  expect(path).to_have_value(old)
  expect(path).to_be_enabled()
  path.fill("D:/Tools/ffmpeg.exe")
  modal.get_by_role("button",name="Далее",exact=True).click()
  modal.get_by_role("button",name="Светлая",exact=True).click()
  # The preview changes CSS, not saved settings.
  assert page.evaluate("document.documentElement.dataset.appearance")=="light"
  assert page.evaluate("localStorage.getItem('dub-appearance')")=="dark"
  sizes=modal.locator(".setup-theme-window").evaluate_all("(els)=>els.map(e=>[e.offsetWidth,e.offsetHeight])")
  modal.get_by_role("button",name="Тёмная",exact=True).click()
  assert page.evaluate("document.documentElement.dataset.appearance")=="dark"
  assert sizes==modal.locator(".setup-theme-window").evaluate_all("(els)=>els.map(e=>[e.offsetWidth,e.offsetHeight])")
  modal.get_by_role("button",name="Светлая",exact=True).click()
  modal.get_by_role("combobox",name="Плавные переходы").click()
  expect(modal.get_by_role("listbox")).to_be_visible()
  modal.get_by_role("option",name="Включены").click()
  modal.get_by_role("button",name="Отмена").click()
  expect(modal).to_have_count(0)
  assert page.evaluate("document.documentElement.dataset.appearance")=="dark"
  trigger.click()
  modal.get_by_role("button",name="Продолжить настройки").click()
  expect(path).to_be_enabled()
  path.fill("D:/Tools/ffmpeg.exe")
  modal.get_by_role("button",name="Далее",exact=True).click()
  modal.get_by_role("button",name="Светлая",exact=True).click()
  modal.get_by_role("button",name="Далее",exact=True).click()
  modal.get_by_role("button",name="Далее",exact=True).click()
  finish=modal.get_by_role("button",name="Приступить")
  expect(finish).to_be_enabled()
  page.evaluate("window.__failSave=true")
  finish.click()
  expect(modal.get_by_role("alert")).to_contain_text("Test save failure")
  assert page.evaluate("document.documentElement.dataset.appearance")=="light"
  assert page.evaluate("localStorage.getItem('dub-appearance')")=="dark"
  page.evaluate("window.__failSave=false");finish.click()
  expect(modal).to_have_count(0)
  assert page.evaluate("document.documentElement.dataset.appearance")=="light"
  assert page.evaluate("JSON.parse(localStorage.getItem('mock-native-settings')).tools.ffmpeg")=="D:/Tools/ffmpeg.exe"
  assert page.evaluate("JSON.parse(localStorage.getItem('mock-native-settings')).qaac_quality")==91
  page.reload();expect(trigger).to_be_enabled();expect(modal).to_have_count(0)
  trigger.click();modal.get_by_role("button",name="Продолжить настройки").click()
  expect(path).to_have_value("D:/Tools/ffmpeg.exe")
  expect(path).to_be_enabled()
  page.keyboard.press("Escape");expect(modal).to_have_count(0)
  assert page.locator(".brand").evaluate("e=>Math.abs(e.getBoundingClientRect().width-document.querySelector('.sidebar .nav').getBoundingClientRect().width)<2")
  page.get_by_role("button",name="Subtitle Sync",exact=True).click()
  expect(page.locator(".sidebar .nav.active")).to_have_text("Subtitle Sync")
  assert page.locator(".sidebar .nav.active").evaluate("e=>getComputedStyle(e).color===getComputedStyle(e.querySelector('svg')).color")
  assert not errors,errors
  browser.close()
  print("PASS: first-run, cancel, repeat, commit, save failure, restart, sidebar width and icon color")
finally:
 server.terminate();server.wait(timeout=10)
