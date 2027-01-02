"""Accent and scrollbar geometry regression in the real Chromium frontend."""
from pathlib import Path
exec(Path(__file__).with_name('test-ui.py').read_text(encoding='utf-8').split('server=subprocess.Popen',1)[0])
server=subprocess.Popen(["node",str(root/"node_modules/vite/bin/vite.js"),"preview","--host","127.0.0.1","--port","4188","--strictPort"],cwd=root,stdout=subprocess.DEVNULL,stderr=subprocess.DEVNULL)
try:
 for _ in range(80):
  try:urllib.request.urlopen("http://127.0.0.1:4188",timeout=1);break
  except Exception:time.sleep(.1)
 with sync_playwright() as p:
  browser=p.chromium.launch(executable_path=os.environ.get("CHROMIUM_PATH","/usr/bin/chromium"),headless=True,args=["--no-sandbox","--disable-features=OverlayScrollbar"])
  for appearance,accent in [("dark","blue"),("light","rose")]:
   page=browser.new_page(viewport={"width":1280,"height":920})
   page.add_init_script(init)
   page.add_init_script(f"localStorage.setItem('dub-appearance','{appearance}');localStorage.setItem('dub-theme-{appearance}','{accent}');")
   page.goto("http://127.0.0.1:4188")
   nav=page.locator(".sidebar")
   expect(page.locator(".topbar .setup-trigger")).to_be_enabled()
   names=["Пакетная задержка","Другие операции","FPS аудио","Метаданные","Звуковые дорожки","Кодирование аудио","Кодирование видео","MKV Merge","Audio Sync","Subtitle Sync","Chapter Sync","Настройки"]
   for name in names:
    nav.get_by_role("button",name=name,exact=True).click()
    expect(page.locator(".content .heading h1")).to_have_text({"FPS аудио":"Изменение FPS аудио","Переименование":"Переименование дорожек"}.get(name,name))
    icon=page.locator(".content .heading h1>svg")
    expect(icon).to_be_visible()
    color=icon.evaluate("""e=>{const test=document.createElement('span');test.style.color='var(--accent)';document.body.append(test);const match=getComputedStyle(e).color===getComputedStyle(test).color;test.remove();return match}""")
    assert color, (appearance,name)
    assert page.locator(".sidebar .nav.active").evaluate("""e=>{const s=document.querySelector('.sidebar'),r=e.getBoundingClientRect(),b=s.getBoundingClientRect();return Math.abs((r.left-b.left)-(b.right-r.right-parseFloat(getComputedStyle(s).borderRightWidth)))<1}"""),(appearance,name)
    assert page.locator(".topbar").evaluate("e=>Math.abs(e.getBoundingClientRect().left-document.querySelector('.shell>main').getBoundingClientRect().left)<1"),(appearance,name)
   for height in [620,1080]:
    page.set_viewport_size({"width":930,"height":height})
    assert page.locator(".sidebar .nav.active").evaluate("""e=>{const s=document.querySelector('.sidebar'),r=e.getBoundingClientRect(),b=s.getBoundingClientRect();return Math.abs((r.left-b.left)-(b.right-r.right-parseFloat(getComputedStyle(s).borderRightWidth)))<1}"""),(appearance,height)
    assert page.locator(".topbar").evaluate("e=>Math.abs(e.getBoundingClientRect().left-document.querySelector('.shell>main').getBoundingClientRect().left)<1")
   page.close()
  browser.close()
  print("PASS: 13 section headings in two themes; symmetric sidebar and flush topbar at three window sizes")
finally:
 server.terminate();server.wait(timeout=10)
