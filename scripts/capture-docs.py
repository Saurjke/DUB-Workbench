"""Capture documentation screenshots of the production UI with synthetic demo data."""
from pathlib import Path
exec((Path(__file__).resolve().parents[1] / 'Tests' / 'test-ui.py').read_text(encoding='utf-8').split('server=subprocess.Popen',1)[0])
init=init.replace("if(cmd==='mux_list') {", r"""
 if(cmd==='mux_list'&&args.kind==='sync'){
  const isOriginal=args.path.includes('orig');
  return Array.from({length:6},(_,i)=>args.path+'/'+(isOriginal?'[Original]':'[Dub Studio]')+' Example Series - '+String(i+1).padStart(2,'0')+'.flac');
 }
 if(cmd==='mux_list'&&['video','audio','subtitles','chapters'].includes(args.kind)){
  const ext={video:'mkv',audio:'flac',subtitles:'ass',chapters:'xml'}[args.kind];
  if(args.path.match(/\.[a-z0-9]+$/i))return [args.path];
  return Array.from({length:6},(_,i)=>args.path+'/Example Series - '+String(i+1).padStart(2,'0')+'.'+ext);
 }
 if(cmd==='audio_sync_streams')return [{index:0,label:'#0 · FLAC · 2 ch'}];
 if(cmd==='audio_sync_analyze'){
  await new Promise(r=>setTimeout(r,140));
  const num=Number((args.reference.match(/- (\d+)/)||[])[1]||1),d=[-994,-3040,70,-987,-996,-992][num-1]||-994;
  const drift=num===2,cut=num===3,pre=num===4;
  const points=Array.from({length:13},(_,i)=>({time_ms:73440+i*105680,delay_ms:drift?Math.round(d+(73440+i*105680)/1000)+[0,-2,1,0,2,-1,0][i%7]:cut?(i<7?70:110):d+[0,-2,1,0,2,-1,0][i%7],score:.78+(i%5)*.045,fine:!cut,accepted:!pre||i!==7,outlier:pre&&i===7}));
  return {method:cut||drift?'spectral':'standard',spectral_attempted:cut||drift,status:drift?'drift':cut?'variable':pre?'uncertain':'constant',delay_ms:cut||pre?null:d,provisional_delay_ms:pre?d:null,before_delay_ms:cut||pre?null:d,tempo:drift?1000/1001:cut||pre?null:1,fps:drift?'24 → 23.976':null,linearity:drift?.9998:null,score:.89,precision_ms:pre||cut?null:5,spread_ms:cut?40:5,reference_ms:1415000,target_ms:1417000,points};
 }
 if(cmd==='subtitle_sync_shift'||cmd==='chapter_sync_shift')return {output:args.path.replace(/\.(ass|xml)$/,'-new.$1'),events:20,clipped:0,removed:0};
 if(cmd==='mux_list') {""")
# Fully populated sample jobs like the native planner, without executing any media.
init=init.replace("if(cmd==='mux_plan')return args.request.videos.map(v=>", "if(cmd==='mux_plan')return args.request.videos.map(v=>").replace("input_size:10485760,audio_count:2", "input_size:1048576000,audio_count:2")
init=init.replace("['3.34','7.1','2.87','92.0','92.0']", "['4.05','8.0','3.09','104.0','104.0']")
server=subprocess.Popen(["node",str(root/"node_modules/vite/bin/vite.js"),"preview","--host","127.0.0.1","--port","4191","--strictPort"],cwd=root,stdout=subprocess.DEVNULL,stderr=subprocess.DEVNULL)
out=root/"docs/assets"
try:
 for _ in range(80):
  try:urllib.request.urlopen("http://127.0.0.1:4191",timeout=1);break
  except Exception:time.sleep(.1)
 with sync_playwright() as p:
  browser=p.chromium.launch(executable_path=os.environ.get("CHROMIUM_PATH","/tmp/chromium"),headless=True,args=["--no-sandbox","--disable-features=OverlayScrollbar"])
  page=browser.new_page(viewport={"width":1450,"height":1080},device_scale_factor=1,reduced_motion="reduce")
  page.add_init_script(init)
  page.goto("http://127.0.0.1:4191")
  nav=page.locator(".sidebar")
  expect(page.locator(".setup-trigger")).to_be_enabled()
  def go(name):
   nav.get_by_role("button",name=name,exact=True).click()
   expect(page.locator(".content .heading h1")).to_be_visible()
  def shot(name,top=True):
   if top:page.locator("main").evaluate("e=>e.scrollTop=0")
   page.mouse.move(2,2)
   page.wait_for_timeout(420)
   # No toast/tooltips in documentation screenshots.
   page.evaluate("document.querySelectorAll('.app-toast,#dub-tooltip').forEach(e=>e.style.visibility='hidden')")
   page.screenshot(path=str(out/(name+".png")),animations="disabled")
   print(name,flush=True)
  shot("home")
  go("Audio Sync")
  page.locator("#sync-reference").fill("D:/Original/Example Series - 01.flac")
  page.locator("#sync-target").fill("D:/Dub Studio/Example Series - 01.flac")
  expect(page.get_by_role("button",name="Анализ",exact=True)).to_be_enabled()
  shot("audio-sync")
  page.get_by_role("button",name="Анализ",exact=True).click()
  expect(page.locator(".sync-table-row")).to_have_count(13)
  shot("audio-sync-detail")
  for episode,name in [(2,"audio-sync-speed"),(3,"audio-sync-edit-difference")]:
   page.locator("#sync-reference").fill(f"D:/Original/Example Series - {episode:02}.flac")
   page.locator("#sync-target").fill(f"D:/Dub Studio/Example Series - {episode:02}.flac")
   page.locator(".sync-analyze").click()
   expect(page.locator(".sync-table-row")).to_have_count(13)
   expect(page.locator(".sync-hero")).to_be_visible()
   page.locator(".sync-hero").scroll_into_view_if_needed()
   shot(name,False)
  page.locator("#sync-reference").fill("D:/Original/Example Series - 01.flac")
  page.locator("#sync-target").fill("D:/Dub Studio/Example Series - 01.flac")

  page.get_by_role("tab",name="Пакетное сравнение").click()
  page.locator("#batch-sync-reference").fill("D:/orig")
  page.get_by_role("button",name="Загрузить — Оригиналы").click()
  expect(page.locator(".batch-match-row")).to_have_count(6)
  page.locator("#batch-sync-target").fill("E:/dub")
  page.get_by_role("button",name="Загрузить — Сравниваемые дорожки").click()
  expect(page.locator(".batch-match-row").first).to_contain_text("Dub Studio")
  shot("audio-sync-batch-matching")
  page.get_by_role("button",name="К проверке").click()
  expect(page.locator(".batch-queue tbody tr")).to_have_count(6)
  page.get_by_role("button",name="Анализ выбранных").click()
  expect(page.locator(".batch-total-progress")).to_have_text("6 / 6 · 100%",timeout=15000)
  shot("audio-sync-batch-queue")
  page.locator(".batch-detail-button").first.click()
  expect(page.locator(".batch-detail-dialog")).to_be_visible()
  shot("audio-sync-batch-detail",False)
  page.keyboard.press("Escape")
  expect(page.locator(".batch-detail-dialog")).not_to_be_visible()
  page.get_by_role("button",name="Передать в Subtitle Sync").click()
  page.locator("#subtitle-source").fill("F:/Subs/Full")
  page.locator("#subtitle-source").press("Enter")
  expect(page.locator(".subtitle-table tbody tr")).to_have_count(6)
  shot("subtitle-sync")
  go("Audio Sync")
  page.get_by_role("button",name="Передать в Chapter Sync").click()
  page.locator("#chapter-source").fill("F:/Chapters/Original")
  page.locator("#chapter-source").press("Enter")
  expect(page.locator(".subtitle-table tbody tr")).to_have_count(6)
  shot("chapter-sync")
  go("MKV Merge")
  def tab(name):page.get_by_role("tab",name=name,exact=True).click()
  def load(kind,path):
   field=page.locator("#mux-source-"+kind);field.fill(path);field.press("Enter")
  load("video","D:/Video")
  expect(page.locator(".mux-video-scroll tbody tr")).to_have_count(6)
  tab("Аудио")
  load("audio","D:/Dub")
  expect(page.locator(".mux-match-row").first.locator(".mux-match-cell").last).to_contain_text("01.flac")
  shot("mkv-matching")
  page.get_by_role("combobox",name="Группа дорожек:",exact=False).click()
  page.get_by_role("option",name="+ Новая группа").click()
  load("audio","D:/Second Dub")
  tab("Субтитры")
  load("subtitles","D:/Subs")
  expect(page.locator(".mux-match-row").first.locator(".mux-match-cell").last).to_contain_text("01.ass")
  tab("Объединение")
  page.locator("#mux-dest").fill("Z:/Final")
  page.get_by_role("button",name="Сформировать очередь",exact=True).click()
  expect(page.locator(".mux-job-queue tbody tr")).to_have_count(6)
  shot("mkv-merge")
  go("Кодирование видео")
  shot("video-encoding")
  go("FPS аудио")
  shot("audio-fps")

  go("Пакетная задержка")
  page.locator("#root").fill("D:/Dub Studio")
  page.locator("#root").press("Enter")
  shot("batch-delay")
  go("Настройки")
  page.get_by_role("tab",name="Аудио").click()
  expect(page.locator("#quality")).to_be_visible()
  shot("settings-audio")
  page.get_by_role("tab",name="Внешний вид").click()
  page.get_by_role("button",name="Светлая",exact=True).click()
  shot("settings-light")
  page.get_by_role("button",name="Тёмная",exact=True).click()
  page.get_by_role("button",name="Мастер настройки",exact=True).click()
  modal=page.locator(".setup-dialog")
  expect(modal).to_be_visible()
  shot("setup-welcome",False)
  modal.get_by_role("button",name="Продолжить настройки").click()
  expect(modal.get_by_role("button",name="Далее",exact=True)).to_be_enabled()
  modal.get_by_role("button",name="Далее",exact=True).click()
  shot("setup-interface",False)
  modal.get_by_role("button",name="Далее",exact=True).click()
  modal.get_by_role("button",name="Далее",exact=True).click()
  expect(modal.get_by_role("button",name="Приступить")).to_be_enabled()
  shot("setup-finish",False)
  modal.get_by_role("button",name="Отмена").click()
  browser.close()
finally:
 server.terminate();server.wait(timeout=10)
