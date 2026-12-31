"""Production frontend regression: cached Audio Sync results with mocked native IPC."""
from pathlib import Path
exec(Path(__file__).with_name('test-ui.py').read_text(encoding='utf-8').split('server=subprocess.Popen',1)[0])
init=init.replace("if(cmd==='load_settings')", """
 if(cmd==='mux_list'&&args.kind==='sync'){
  if(args.path==='D:/orig')return ['D:/orig/[Reference] Demo Series - 01 [BD 1080p].flac','D:/orig/[Reference] Demo Series - 02 [BD 1080p].flac','D:/orig/[Reference] Demo Series - 03 [BD 1080p].flac'];
  if(args.path==='E:/dub')return ['E:/dub/[Dub] Demo Series 03.flac','E:/dub/[Dub] Demo Series 01.flac','E:/dub/[Dub] Demo Series 05.flac'];
  return [args.path];
 }
 if(cmd==='audio_sync_streams'){
  await new Promise(r=>setTimeout(r,60));
  return [{index:2,label:'#2 · FLAC'},{index:3,label:'#3 · AAC'}];
 }
 if(cmd==='audio_sync_analyze'){
  await window.__emit('audio-sync-progress',{percent:45,stage:'Сопоставление'});
  await new Promise(r=>setTimeout(r,500));
  if(args.reference.includes('03'))return {cached:window.cacheHit===true,status:'uncertain',delay_ms:null,provisional_delay_ms:-569,tempo:null,fps:null,score:.73,precision_ms:null,spread_ms:20,reference_ms:95000,target_ms:92000,points:[{time_ms:10000,delay_ms:-995,score:.73,fine:true,accepted:true}]};
  return {cached:window.cacheHit===true,status:'constant',delay_ms:-994,tempo:1,fps:null,score:.91,precision_ms:5,spread_ms:7,reference_ms:95000,target_ms:92000,points:[{time_ms:10000,delay_ms:-994,score:.91,fine:true,accepted:true},{time_ms:80000,delay_ms:-995,score:.92,fine:true,accepted:true}]};
 }
 if(cmd==='cancel_tasks')return null;
 if(cmd==='load_settings')""")
init=init.replace("if(cmd==='mux_inspect')return", "if(cmd==='mux_inspect'){await new Promise(r=>setTimeout(r,args.path.includes('01')?120:args.path.includes('02')?1800:350));if(args.path.includes('03'))throw Error('Test unreadable');} if(cmd==='mux_inspect')return")
init=init.replace("if(cmd==='scan_tool'){",r"""if(cmd==='scan_tool'&&args.request.kind==='folders'){
  const r=args.request;
  return {rows:[...new Set(r.text.split(/\r?\n/).map(x=>x.trim()).filter(x=>/^[+-]?\d+$/.test(x)).map(Number))].map(d=>{
   const name=d>=0?'+'+d:String(d),output=r.root+'/'+name;
   return {input:output,output,name,engine:'Папка',warning:d===-994?'Папка уже существует':null}
  }),issue:null};
 }
 if(cmd==='scan_tool'){""")
server=subprocess.Popen(["node",str(root/"node_modules/vite/bin/vite.js"),"preview","--host","127.0.0.1","--port","4179","--strictPort"],cwd=root,stdout=subprocess.DEVNULL,stderr=subprocess.DEVNULL)
try:
    for _ in range(80):
        try:
            urllib.request.urlopen("http://127.0.0.1:4179",timeout=1);break
        except Exception:time.sleep(.1)
    with sync_playwright() as p:
        browser=p.chromium.launch(executable_path=os.environ.get("CHROMIUM_PATH","/usr/bin/chromium"),headless=True,args=["--no-sandbox","--disable-background-networking"])
        page=browser.new_page(viewport={"width":1450,"height":920})
        errors=[];page.on("pageerror",lambda e:errors.append(str(e)))
        page.add_init_script(init)
        def check_transfer_spacing(scope):
            buttons=scope.locator(".sync-transfer button")
            expect(buttons).to_have_count(2)
            for width in (930,1450,1920):
                page.set_viewport_size({"width":width,"height":920})
                a,b=[buttons.nth(i).bounding_box() for i in range(2)]
                assert (b["x"]-a["x"]-a["width"]>=11 if abs(a["y"]-b["y"])<1 else b["y"]-a["y"]-a["height"]>=11),(width,a,b)
            page.set_viewport_size({"width":1450,"height":920})
        page.goto("http://127.0.0.1:4179")
        page.locator(".sidebar").get_by_role("button",name="Audio Sync",exact=True).click()
        page.locator("#sync-reference").fill("D:/original.flac")
        page.locator("#sync-target").fill("E:/dub.flac")
        analyze=page.get_by_role("button",name="Анализ",exact=True)
        analyze.click()
        expect(page.locator(".sync-hero strong")).to_contain_text("994")
        expect(page.locator(".sync-cache-label")).to_have_count(0)
        page.evaluate("window.cacheHit=true")
        analyze.click()
        expect(page.locator(".sync-cache-label")).to_have_text("Из кэша")
        expect(page.locator(".sync-hero strong")).to_contain_text("994")
        assert page.evaluate("window.__requests.filter(r=>r.cmd==='audio_sync_analyze').length")==2
        check_transfer_spacing(page)
        page.get_by_role("tab",name="Пакетное сравнение").click()
        page.locator("#batch-sync-reference").fill("D:/orig")
        page.get_by_role("button",name="Загрузить — Оригиналы").click()
        page.locator("#batch-sync-target").fill("E:/dub")
        page.get_by_role("button",name="Загрузить — Сравниваемые дорожки").click()
        expect(page.locator(".batch-match-row")).to_have_count(4)
        page.get_by_role("button",name="К проверке").click()
        queue=page.locator(".batch-queue tbody tr")
        expect(queue).to_have_count(2)
        page.get_by_role("button",name="Анализ выбранных").click()
        expect(queue.locator(".sync-cached-row")).to_have_count(2)
        expect(queue.nth(1)).to_contain_text("569")
        queue.nth(0).locator(".batch-detail-button").click()
        expect(page.get_by_role("dialog").locator(".sync-cache-label")).to_have_text("Из кэша")
        check_transfer_spacing(page.get_by_role("dialog"))
        assert not errors,errors
        browser.close()
        print("Audio Sync cache UI and transfer spacing: OK")
finally:
    server.terminate()
    server.wait(timeout=10)
