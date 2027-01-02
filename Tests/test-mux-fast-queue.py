"""MKV Merge queue, separate counts, preparation and post-run unlock regression."""
from pathlib import Path
exec(Path(__file__).with_name('test-ui.py').read_text(encoding='utf-8').split('server=subprocess.Popen',1)[0])
init=init.replace("if(cmd==='mux_list') {", """if(cmd==='mux_list'&&args.kind!=='attachment'){
 const ext={video:'mkv',audio:'flac',subtitles:'ass',chapters:'xml'}[args.kind];
 return Array.from({length:51},(_,i)=>args.path+'/'+String(i+1).padStart(2,'0')+'.'+ext);
 }
 if(cmd==='mux_list') {""")
init=init.replace("if(cmd==='mux_inspect')return", "if(cmd==='mux_inspect') {await new Promise(r=>setTimeout(r,2000));return").replace("details:{container:{recognized:true}}};","details:{container:{recognized:true}}};}")
init=init.replace("await window.__emit('mux-job',{input,status:'running'", "await new Promise(r=>setTimeout(r,500));await window.__emit('mux-job',{input,status:'running'")
init=init.replace("if(cmd==='load_settings')", "if(cmd==='plugin:window|set_progress_bar')return null; if(cmd==='load_settings')")+"\nmockWindows('main');"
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
  page.locator(".sidebar").get_by_role("button",name="MKV Merge",exact=True).click()
  def tab(name):page.get_by_role("tab",name=name,exact=True).click()
  def load(kind,path):
   field=page.locator("#mux-source-"+kind);field.fill(path);field.press("Enter")
  load("video","D:/videos")
  expect(page.locator(".mux-video-scroll tbody tr")).to_have_count(51)
  tab("Аудио")
  for i in range(4):
   if i:
    page.get_by_role("combobox",name="Группа дорожек:",exact=False).click()
    page.get_by_role("option",name="+ Новая группа").click()
   load("audio",f"D:/audio{i}")
   expect(page.locator(".mux-match-row").first.locator(".mux-match-cell").last).to_contain_text("01.flac")
  row=page.locator(".mux-match-row").nth(49);row.click()
  expect(row).to_have_class("mux-match-row chosen")
  assert row.locator(".mux-match-cell").first.evaluate("e=>getComputedStyle(e).boxShadow")!="none"
  tab("Субтитры")
  for i in range(2):
   if i:
    page.get_by_role("combobox",name="Группа дорожек:",exact=False).click()
    page.get_by_role("option",name="+ Новая группа").click()
   load("subtitles",f"D:/subs{i}")
   expect(page.locator(".mux-match-row").first.locator(".mux-match-cell").last).to_contain_text("01.ass")
  tab("Объединение")
  page.locator("#mux-dest").fill("Z:/output")
  plan=page.get_by_role("button",name="Сформировать очередь",exact=True)
  expect(plan).to_be_enabled()
  expect(plan).to_have_text("")
  expect(page.locator(".mux-job-queue .section-head").get_by_role("button",name="Очистить",exact=True)).to_have_text("")
  plan.click()
  jobs=page.locator(".mux-job-queue tbody tr")
  expect(jobs).to_have_count(51)
  audio=jobs.first.get_by_role("button",name="Параметры аудио 01.mkv")
  subs=jobs.first.get_by_role("button",name="Параметры субтитров 01.mkv")
  expect(audio).to_have_text("4");expect(subs).to_have_text("2")
  audio.click()
  modal=page.get_by_role("dialog",name="Параметры дорожек задания")
  modal.get_by_role("combobox",name="Группа дорожек").click()
  expect(modal.get_by_role("option")).to_have_count(4)
  expect(modal.get_by_role("option",name="Субтитры 1")).to_have_count(0)
  page.keyboard.press("Escape")
  modal.get_by_role("textbox",name="Название дорожки").fill("Override")
  modal.get_by_role("button",name="Применить").click()
  expect(modal).to_have_count(0)
  assert page.evaluate("window.__requests.filter(r=>r.cmd==='mux_plan').length")==1
  subs.click()
  modal.get_by_role("combobox",name="Группа дорожек").click()
  expect(modal.get_by_role("option")).to_have_count(2)
  expect(modal.get_by_role("option",name="Аудио 1")).to_have_count(0)
  page.keyboard.press("Escape")
  modal.get_by_role("button",name="Отмена").click()
  page.get_by_role("checkbox",name="Выбрать все задания").uncheck()
  jobs.first.locator("input").check()
  page.locator(".mux-job-queue .section-head").get_by_role("button",name="Запустить",exact=True).click()
  expect(jobs.first.locator(".status")).to_contain_text("Подготовка")
  expect(page.locator(".mux-start")).to_have_count(2)
  for control in page.locator(".mux-start").all():expect(control).to_have_text("Обработка…")
  expect(page.get_by_role("button",name="Пауза",exact=True)).to_have_count(2)
  expect(page.get_by_role("button",name="Остановить",exact=True)).to_have_count(2)
  expect(page.locator(".mux-control-divider")).to_have_count(1)
  expect(page.locator(".brand-mark")).to_have_class("brand-mark busy")
  expect(jobs.first.locator(".status")).to_have_text("Готово",timeout=8000)
  expect(page.locator("#mux-dest")).to_be_enabled()
  expect(page.locator(".app-toast")).to_contain_text("Объединение завершено")
  for control in page.locator(".mux-start").all():expect(control).to_have_text("Запустить")
  expect(page.locator(".brand-mark")).to_have_class("brand-mark")
  assert page.evaluate("window.__requests.some(r=>r.cmd==='plugin:window|set_progress_bar'&&r.args.value.status==='indeterminate')")
  assert page.evaluate("window.__requests.filter(r=>r.cmd==='plugin:window|set_progress_bar').at(-1).args.value.status")== "none"
  assert page.evaluate("window.__requests.filter(r=>r.cmd==='mux_run').at(-1).args.request.groups[0].overrides[0].name")=="Override"
  audio.click();expect(modal.get_by_role("textbox",name="Название дорожки")).to_be_disabled()
  modal.get_by_role("button",name="Закрыть",exact=True).click()
  tab("Аудио");expect(page.get_by_role("button",name="Удалить группу")).to_be_enabled()
  tab("Объединение");expect(jobs).to_have_count(51)
  for width in (930,1450,1920):
   page.set_viewport_size({"width":width,"height":920})
   assert page.evaluate("document.documentElement.scrollWidth<=innerWidth"),width
  assert not errors,errors
  browser.close()
  print("PASS: 51 jobs; separate audio/subtitle counts and modals; no replan; preparation, unlock and taskbar activity")
finally:
 server.terminate();server.wait(timeout=10)
