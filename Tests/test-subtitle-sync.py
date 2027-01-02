"""Regression for batch transfer, per-episode assignment and manual correction."""
from pathlib import Path
exec(Path(__file__).with_name('test-sync-batch.py').read_text(encoding='utf8').split('server=subprocess.Popen(["node"',1)[0].replace("exec(Path(__file__).with_name('test-ui.py').read_text(encoding='utf-8').split('server=subprocess.Popen',1)[0])","exec(Path(__file__).with_name('test-ui.py').read_text(encoding='utf-8').split('server=subprocess.Popen',1)[0])"))
init=init.replace("if(cmd==='mux_list'&&args.kind==='sync')", """if(cmd==='mux_list'&&args.kind==='subtitles'){
 if(args.path==='F:/subs')return ['F:/subs/Demo Series 03.ass','F:/subs/Demo Series 01.ass','F:/subs/Demo Series 02.ass'];
 return [args.path];
 }
 if(cmd==='subtitle_sync_shift'){await new Promise(r=>setTimeout(r,350));return {output:args.path.split('/').slice(0,-2).join('/')+'/'+args.path.split('/').at(-1).replace(/\\.ass$/,'-new.ass'),events:20,clipped:0,removed:0};}
 if(cmd==='mux_list'&&args.kind==='sync')""")
server=subprocess.Popen(["node",str(root/"node_modules/vite/bin/vite.js"),"preview","--host","127.0.0.1","--port","4185","--strictPort"],cwd=root,stdout=subprocess.DEVNULL,stderr=subprocess.DEVNULL)
try:
 for _ in range(80):
  try:urllib.request.urlopen("http://127.0.0.1:4185",timeout=1);break
  except Exception:time.sleep(.1)
 with sync_playwright() as p:
  browser=p.chromium.launch(executable_path=os.environ.get("CHROMIUM_PATH","/usr/bin/chromium"),headless=True,args=["--no-sandbox"])
  page=browser.new_page(viewport={"width":1450,"height":920})
  errors=[];page.on("pageerror",lambda e:errors.append(str(e)))
  page.add_init_script(init);page.goto("http://127.0.0.1:4185")
  expect(page.locator(".sidebar").get_by_role("button",name="Subtitle Sync",exact=True).locator("xpath=preceding-sibling::*[1]")).to_have_text("ИСПРАВЛЕНИЕ")
  page.locator(".sidebar").get_by_role("button",name="Пакетная задержка",exact=True).click()
  ref_header=page.locator(".delay-queue .section-head").bounding_box()["height"]
  ref_columns=page.locator(".delay-queue thead").bounding_box()["height"]
  def check_layout():
   panel=page.locator(".subtitle-queue")
   head=panel.locator(".section-head")
   table=panel.locator("table")
   pbox=panel.bounding_box();hbox=head.bounding_box();tbox=table.bounding_box()
   assert abs(hbox["height"]-ref_header)<1,(hbox,ref_header)
   assert abs(table.locator("thead").bounding_box()["height"]-ref_columns)<1
   assert abs(hbox["width"]-(pbox["width"]-2))<1
   assert abs(tbox["width"]-(pbox["width"]-2))<1
   assert abs(tbox["x"]-hbox["x"])<1
   left=table.locator("thead .check").bounding_box()
   right=table.locator("thead .action-col").bounding_box()
   assert right["width"]>=left["width"]+12
   first=table.locator("tbody tr").first
   checkbox=first.locator(".check input").bounding_box()
   remove=first.locator(".remove-row").bounding_box()
   left_inset=checkbox["x"]-tbox["x"]
   right_inset=tbox["x"]+tbox["width"]-remove["x"]-remove["width"]
   assert abs(left_inset-right_inset)<=4,(left_inset,right_inset)
   if table.locator("th.subtitle-episode-col").count():
    assert first.locator(".subtitle-episode-col").evaluate("e=>parseFloat(getComputedStyle(e).paddingLeft)")>=16
  page.locator(".sidebar").get_by_role("button",name="Audio Sync",exact=True).click()
  page.get_by_role("tab",name="Пакетное сравнение").click()
  page.locator("#batch-sync-reference").fill("D:/orig")
  page.get_by_role("button",name="Загрузить — Оригиналы").click()
  expect(page.locator(".batch-match-row")).to_have_count(3)
  page.locator("#batch-sync-target").fill("E:/dub")
  page.get_by_role("button",name="Загрузить — Сравниваемые дорожки").click()
  expect(page.locator(".batch-match-row")).to_have_count(4)
  page.get_by_role("button",name="К проверке").click()
  expect(page.locator(".batch-queue tbody tr")).to_have_count(2)
  page.get_by_role("button",name="Анализ выбранных").click()
  expect(page.locator(".batch-total-progress")).to_have_text("2 / 2 · 100%",timeout=15000)
  page.get_by_role("button",name="Передать в Subtitle Sync").click()
  expect(page.get_by_role("tab",name="Пакетное исправление")).to_have_attribute("aria-selected","true")
  expect(page.locator(".source-row").get_by_role("button",name="Папка",exact=True)).to_be_visible()
  expect(page.locator(".source-row").get_by_role("button",name="Файлы",exact=True)).to_have_count(0)
  expect(page.locator(".source-row").get_by_role("button",name="Файл",exact=True)).to_have_count(0)
  page.locator("#subtitle-source").fill("F:/subs")
  page.locator("#subtitle-source").press("Enter")
  rows=page.locator(".subtitle-table tbody tr")
  expect(rows).to_have_count(3)
  check_layout()
  expect(page.locator(".subtitle-table th")).to_have_count(6)
  expect(page.locator(".subtitle-table th",has_text="Данные Audio Sync")).to_have_count(0)
  expect(rows.nth(0).locator(".filename")).to_contain_text("Demo Series 03.flac")
  for i in range(2):expect(rows.nth(i).locator(".processing-status")).to_have_text("—")
  expect(rows.nth(2).locator(".processing-status")).to_have_text("Ожидает параметров")
  expect(rows.nth(0).locator("input[type=number]")).to_have_value("-569")
  expect(rows.nth(0).locator("input[type=checkbox]")).not_to_be_checked()
  expect(rows.nth(1).locator("input[type=number]")).to_have_value("-994")
  expect(rows.nth(1).locator("input[type=checkbox]")).to_be_checked()
  expect(rows.nth(2).locator("input[type=number]")).to_have_value("")
  rows.nth(0).locator("input[type=checkbox]").check()
  page.get_by_role("button",name="Запустить обработку").click()
  expect(rows.nth(0).locator(".processing-status")).to_have_text("Обработка")
  expect(rows.nth(1).locator(".processing-status")).to_have_text("Ожидание")
  expect(rows.nth(0)).to_contain_text("Готово")
  expect(rows.nth(1)).to_contain_text("Готово")
  rows.nth(1).locator(".filename").scroll_into_view_if_needed()
  page.wait_for_timeout(250)
  page.mouse.move(10,10)
  rows.nth(1).locator(".filename").hover()
  tip=page.locator("#dub-tooltip")
  expect(tip.locator("strong")).to_have_text(["Исходный","Результат"])
  expect(tip.locator("div").first).to_contain_text("F:/subs/Demo Series 01.ass")
  expect(tip).to_contain_text("F:/Demo Series 01-new.ass")
  assert "Demo Series 01.flac" not in tip.inner_text()
  assert tip.locator(":scope > div").nth(1).evaluate("e=>parseFloat(getComputedStyle(e).marginTop)")>=12
  expect(rows.nth(2).locator(".processing-status")).to_have_text("Ожидает параметров")
  result=page.evaluate("window.__requests.filter(r=>r.cmd==='subtitle_sync_shift').map(r=>r.args)")
  assert len(result)==2 and result[0]['delay']==-569 and result[1]['delay']==-994,result
  page.get_by_role("tab",name="Простое исправление").click()
  expect(page.locator(".source-row").get_by_role("button",name="Файл",exact=True)).to_be_visible()
  expect(page.locator(".source-row").get_by_role("button",name="Папка",exact=True)).to_have_count(0)
  page.locator("#subtitle-source").fill("F:/subs/Simple 01.ass")
  page.locator("#subtitle-source").press("Enter")
  expect(rows).to_have_count(1)
  expect(rows.first).to_contain_text("Simple 01.ass")
  check_layout()
  expect(page.locator(".subtitle-table th")).to_have_count(5)
  expect(rows.first.locator(".processing-status")).to_have_text("—")
  page.get_by_role("button",name="Запустить обработку").click()
  expect(rows.first).to_contain_text("Готово")
  rows.first.locator(".filename").hover()
  expect(tip.locator("strong")).to_have_text(["Исходный","Результат"])
  expect(tip).to_contain_text("F:/Simple 01-new.ass")
  assert not errors,errors
  browser.close()
  print("PASS: episode matching, preliminary selection, missing episode, batch and simple output")
finally:
 server.terminate();server.wait(timeout=10)
