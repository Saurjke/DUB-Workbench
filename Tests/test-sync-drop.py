"""Regression for native Tauri drag coordinates, independent source zones and DPI."""
from pathlib import Path
exec(Path(__file__).with_name('test-sync-batch.py').read_text(encoding='utf8').split('server=subprocess.Popen(["node"',1)[0])
server=subprocess.Popen(["node",str(root/"node_modules/vite/bin/vite.js"),"preview","--host","127.0.0.1","--port","4191","--strictPort"],cwd=root,stdout=subprocess.DEVNULL,stderr=subprocess.DEVNULL)
try:
 for _ in range(80):
  try:urllib.request.urlopen("http://127.0.0.1:4191",timeout=1);break
  except Exception:time.sleep(.1)
 else:raise RuntimeError('preview unavailable')
 with sync_playwright() as p:
  browser=p.chromium.launch(executable_path=os.environ.get("CHROMIUM_PATH","/usr/bin/chromium"),headless=True,args=["--no-sandbox","--disable-background-networking","--proxy-server=http://127.0.0.1:9","--proxy-bypass-list=127.0.0.1;localhost"])
  for dpi,width in [(1,1450),(1.5,930),(2,1920)]:
   page=browser.new_page(viewport={"width":width,"height":920},device_scale_factor=dpi)
   errors=[];page.on("pageerror",lambda e:errors.append(str(e)))
   page.add_init_script(init);page.goto("http://127.0.0.1:4191")
   page.locator(".sidebar").get_by_role("button",name="Audio Sync",exact=True).click()
   page.get_by_role("tab",name="Пакетное сравнение").click()
   left=page.locator('.sync-drop-zone[data-side=reference]')
   right=page.locator('.sync-drop-zone[data-side=target]')
   overlay=page.locator('.sync-drop-overlay')
   def emit(event,paths=None,x=None):
    data={}
    if paths is not None:data['paths']=paths
    if x is not None:data['position']={'x':x*dpi,'y':400*dpi}
    page.evaluate("([event,data])=>window.__emit('tauri://drag-'+event,data)",[event,data])
   def drag(paths,start,end,move=True):
    emit('enter',paths,start)
    expect(overlay).to_be_visible()
    if move:
     emit('over',x=end)
     expect(left if end<width/2 else right).to_have_class(re.compile(r'\bactive\b'))
     expect(right if end<width/2 else left).not_to_have_class(re.compile(r'\bactive\b'))
    emit('drop',paths,end)
    expect(overlay).to_have_count(0)
   ref=page.locator('#batch-sync-reference');target=page.locator('#batch-sync-target')
   # Focus intentionally contradicts the actual drop side.
   target.focus()
   drag(['D:/orig'],width*.75,width*.25)
   expect(ref).to_have_value('D:/orig')
   expect(target).to_have_value('')
   expect(page.locator('.batch-match-row')).to_have_count(3)
   expect(page.get_by_role('button',name='Папка — Оригиналы',exact=True)).to_be_enabled()
   ref.focus()
   drag(['E:/dub'],width*.25,width*.75)
   expect(target).to_have_value('E:/dub')
   expect(ref).to_have_value('D:/orig')
   expect(page.locator('.batch-match-row')).to_have_count(4)
   expect(page.get_by_role('button',name='Папка — Сравниваемые дорожки',exact=True)).to_be_enabled()
   # Drop-position wins even if the last drag-over event is stale.
   drag(['E:/new-dub'],width*.25,width*.75,move=False)
   expect(target).to_have_value('E:/new-dub')
   expect(ref).to_have_value('D:/orig')
   expect(page.get_by_role('button',name='Папка — Сравниваемые дорожки',exact=True)).to_be_enabled()
   emit('enter',['D:/cancel'],width*.25)
   expect(overlay).to_be_visible()
   emit('leave')
   expect(overlay).to_have_count(0)
   expect(ref).to_have_value('D:/orig')
   page.get_by_role('tab',name='Простое сравнение').click()
   drag(['D:/dub.mka'],width*.25,width*.75)
   expect(page.locator('#sync-target')).to_have_value('D:/dub.mka')
   expect(page.locator('#sync-reference')).to_have_value('')
   drag(['D:/ref.flac'],width*.75,width*.25)
   expect(page.locator('#sync-reference')).to_have_value('D:/ref.flac')
   expect(page.locator('#sync-target')).to_have_value('D:/dub.mka')
   emit('enter',['D:/first.flac','D:/second.mka'],width*.25)
   expect(left).to_contain_text('Первый файл')
   expect(right).to_contain_text('Второй файл')
   emit('drop',['D:/first.flac','D:/second.mka'],width*.25)
   expect(page.locator('#sync-reference')).to_have_value('D:/first.flac')
   expect(page.locator('#sync-target')).to_have_value('D:/second.mka')
   page.get_by_role('tab',name='Пакетное сравнение').click()
   expect(ref).to_have_value('D:/orig')
   expect(target).to_have_value('E:/new-dub')
   assert not errors,errors
   page.close()
  browser.close()
  print('PASS: Audio Sync drop zones, physical coordinates at 100/150/200% DPI, focus independence, replacement, cancellation, single and paired file drops')
finally:
 server.terminate();server.wait(timeout=10)
