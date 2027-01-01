"""Production UI regression for both Chapter Sync transfer routes and queues."""
from pathlib import Path
exec(Path(__file__).with_name('test-sync-batch.py').read_text(encoding='utf8').split('server=subprocess.Popen(["node"',1)[0])
init=init.replace("if(cmd==='mux_list'&&args.kind==='sync')", """if(cmd==='mux_list'&&args.kind==='chapters'){
 if(args.path==='F:/chapters')return ['F:/chapters/Demo Series S01E03_chapters.xml','F:/chapters/Demo Series S01E01_chapters.xml','F:/chapters/Demo Series S01E02_chapters.xml','F:/chapters/Demo Series S01E01_chapters-new.xml','F:/chapters/readme.txt'];
 return [args.path];
 }
 if(cmd==='chapter_sync_shift'){await new Promise(r=>setTimeout(r,150));return {output:args.path.split('/').slice(0,-2).join('/')+'/'+args.path.split('/').at(-1).replace(/\\.xml$/,'-new.xml'),events:8,clipped:0};}
 if(cmd==='mux_list'&&args.kind==='sync')""")
server=subprocess.Popen(["node",str(root/"node_modules/vite/bin/vite.js"),"preview","--host","127.0.0.1","--port","4186","--strictPort"],cwd=root,stdout=subprocess.DEVNULL,stderr=subprocess.DEVNULL)
try:
 for _ in range(80):
  try:urllib.request.urlopen("http://127.0.0.1:4186",timeout=1);break
  except Exception:time.sleep(.1)
 with sync_playwright() as p:
  browser=p.chromium.launch(executable_path=os.environ.get("CHROMIUM_PATH","/usr/bin/chromium"),headless=True,args=["--no-sandbox"])
  page=browser.new_page(viewport={"width":1450,"height":920})
  errors=[];page.on("pageerror",lambda e:errors.append(str(e)))
  page.add_init_script(init);page.goto("http://127.0.0.1:4186")
  nav=page.locator(".sidebar")
  expect(nav.get_by_role("button",name="Chapter Sync",exact=True).locator("xpath=preceding-sibling::*[1]")).to_have_text("Subtitle Sync")
  nav.get_by_role("button",name="Audio Sync",exact=True).click()
  page.get_by_role("tab",name="Пакетное сравнение").click()
  page.locator("#batch-sync-reference").fill("D:/orig")
  page.get_by_role("button",name="Загрузить — Оригиналы").click()
  expect(page.locator(".batch-match-row")).to_have_count(3)
  page.locator("#batch-sync-target").fill("E:/dub")
  page.get_by_role("button",name="Загрузить — Сравниваемые дорожки").click()
  expect(page.locator(".batch-match-row")).to_have_count(4)
  page.get_by_role("button",name="К проверке").click()
  page.get_by_role("button",name="Анализ выбранных").click()
  expect(page.locator(".batch-total-progress")).to_have_text("2 / 2 · 100%",timeout=15000)
  page.get_by_role("button",name="Передать в Chapter Sync").click()
  expect(page.get_by_role("tab",name="Пакетное исправление")).to_have_attribute("aria-selected","true")
  expect(page.locator(".source-row").get_by_role("button",name="Папка",exact=True)).to_be_visible()
  expect(page.locator(".source-row").get_by_role("button",name="Файлы",exact=True)).to_have_count(0)
  expect(page.locator(".source-row").get_by_role("button",name="Файл",exact=True)).to_have_count(0)
  page.locator("#chapter-source").fill("F:/chapters")
  page.locator("#chapter-source").press("Enter")
  rows=page.locator(".subtitle-table tbody tr")
  expect(rows).to_have_count(3)
  for i in range(2):expect(rows.nth(i).locator(".processing-status")).to_have_text("—")
  expect(rows.nth(2).locator(".processing-status")).to_have_text("Ожидает параметров")
  expect(rows.nth(0).locator("input[type=number]")).to_have_value("-569")
  expect(rows.nth(0).locator("input[type=checkbox]")).not_to_be_checked()
  expect(rows.nth(1).locator("input[type=number]")).to_have_value("-994")
  expect(rows.nth(1).locator("input[type=checkbox]")).to_be_checked()
  expect(rows.nth(2).locator("input[type=number]")).to_have_value("")
  rows.nth(0).locator("input[type=checkbox]").check()
  page.get_by_role("button",name="Запустить обработку").click()
  expect(rows.nth(0).locator(".processing-status")).to_have_text("Готово")
  expect(rows.nth(1).locator(".processing-status")).to_have_text("Готово")
  expect(rows.nth(2).locator(".processing-status")).to_have_text("Ожидает параметров")
  calls=page.evaluate("window.__requests.filter(r=>r.cmd==='chapter_sync_shift').map(r=>r.args)")
  assert [r['delay'] for r in calls]==[-569,-994],calls
  # The other correction pane starts empty, and switching back restores chapter state.
  nav.get_by_role("button",name="Subtitle Sync",exact=True).click()
  expect(page.locator("#subtitle-source")).to_have_value("")
  nav.get_by_role("button",name="Chapter Sync",exact=True).click()
  expect(rows).to_have_count(3)
  nav.get_by_role("button",name="Audio Sync",exact=True).click()
  page.locator(".batch-detail-button").first.click()
  page.locator(".batch-detail-dialog").get_by_role("button",name="Передать в Chapter Sync").click()
  expect(page.get_by_role("tab",name="Простое исправление")).to_have_attribute("aria-selected","true")
  expect(page.locator(".source-row").get_by_role("button",name="Файл",exact=True)).to_be_visible()
  expect(page.locator(".source-row").get_by_role("button",name="Папка",exact=True)).to_have_count(0)
  page.locator("#chapter-source").fill("F:/chapters/Demo Series S01E01_chapters.xml")
  page.locator("#chapter-source").press("Enter")
  expect(rows).to_have_count(1)
  expect(rows.first.locator(".delay")).to_have_text("-994")
  page.get_by_role("button",name="Запустить обработку").click()
  expect(rows.first.locator(".processing-status")).to_have_text("Готово")
  assert not errors,errors
  browser.close()
  print("PASS: Chapter Sync batch and single report transfer, confirmed/preliminary/missing offsets, filtering and independent state")
finally:
 server.terminate();server.wait(timeout=10)
