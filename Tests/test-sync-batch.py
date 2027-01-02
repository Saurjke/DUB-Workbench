"""Production frontend regression: batch matching and incremental metadata."""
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
  if(window.zeroDelay&&args.reference.includes('03'))return {status:'constant',delay_ms:-0,tempo:1,fps:null,score:.99,precision_ms:1,spread_ms:0,reference_ms:95000,target_ms:95000,points:[{time_ms:10000,delay_ms:0,score:.99,fine:true,accepted:true}]};
  if(args.method==='spectral'&&args.reference.includes('03'))return {method:'spectral',spectral_attempted:true,status:'variable',delay_ms:null,provisional_delay_ms:80,tempo:null,fps:null,score:.65,precision_ms:null,spread_ms:160,reference_ms:95000,target_ms:95000,points:[{time_ms:10000,delay_ms:80,score:.65,fine:false,accepted:true}]};
  if(args.reference.includes('03'))return {status:'uncertain',delay_ms:null,provisional_delay_ms:-569,tempo:null,fps:null,score:.73,precision_ms:null,spread_ms:20,reference_ms:95000,target_ms:92000,points:[{time_ms:10000,delay_ms:-995,score:.73,fine:true,accepted:true}]};
  return {status:'constant',delay_ms:-994,tempo:1,fps:null,score:.91,precision_ms:5,spread_ms:7,reference_ms:95000,target_ms:92000,points:[{time_ms:10000,delay_ms:-994,score:.91,fine:true,accepted:true},{time_ms:80000,delay_ms:-995,score:.92,fine:true,accepted:true}]};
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
        browser=p.chromium.launch(executable_path=os.environ.get("CHROMIUM_PATH","/usr/bin/chromium"),headless=True,args=["--no-sandbox","--disable-background-networking","--disable-component-update","--disable-sync","--disable-breakpad","--disable-crash-reporter","--proxy-server=http://127.0.0.1:9","--proxy-bypass-list=127.0.0.1;localhost"])
        page=browser.new_page(viewport={"width":1450,"height":920})
        errors=[];page.on("pageerror",lambda e:errors.append(str(e)))
        page.add_init_script(init)
        page.add_init_script("Object.defineProperty(navigator, 'clipboard', {value:{writeText: async text=>{window.__clipboard=text}}})")
        page.goto("http://127.0.0.1:4179")
        def nav(name):page.locator(".sidebar").get_by_role("button",name=name,exact=True).click()
        nav("Audio Sync")
        page.locator("#sync-reference").fill("D:/simple.flac")
        page.get_by_role("tab",name="Пакетное сравнение").click()
        expect(page.locator(".batch-actions .form-informer")).to_contain_text("Перетащите папку в левую или правую зону.")
        expect(page.locator(".batch-match .queue-footer .form-informer")).to_contain_text("Выберите файл слева или справа")
        assert page.locator(".batch-match .queue-footer .form-informer").evaluate("(e)=>getComputedStyle(e).borderLeftWidth")=="3px"

        page.locator("#batch-sync-reference").fill("D:/orig")
        page.get_by_role("button",name="Загрузить — Оригиналы").click()
        # Originals are visible independently, before the second source is loaded.
        rows=page.locator(".batch-match-row")
        expect(rows).to_have_count(3)
        expect(rows.nth(0).locator(".batch-match-cell").first).to_contain_text("Demo Series - 01")
        expect(rows.nth(0).locator(".batch-match-cell").last).to_have_text("1—")
        assert page.locator(".sync-mode-tabs").bounding_box()["width"]<page.locator(".sync-tab-content.batch-sync").bounding_box()["width"]
        assert page.locator(".sync-navigation .sync-segments").bounding_box()["width"]<page.locator(".sync-tab-content.batch-sync").bounding_box()["width"]
        mode_rect=page.locator(".sync-mode-tabs").bounding_box()
        seg_rect=page.locator(".sync-navigation .sync-segments").bounding_box()
        assert abs(mode_rect["y"]+mode_rect["height"]/2-seg_rect["y"]-seg_rect["height"]/2)<1
        assert seg_rect["x"]>=mode_rect["x"]+mode_rect["width"]
        page.locator("#batch-sync-target").fill("E:/dub")
        page.get_by_role("button",name="Загрузить — Сравниваемые дорожки").click()
        rows=page.locator(".batch-match-row")
        expect(rows).to_have_count(4)
        expect(rows.nth(0)).to_contain_text("Demo Series 01.flac")
        expect(rows.nth(1).locator(".batch-match-cell").last).to_have_text("2—")
        expect(rows.nth(2)).to_contain_text("Demo Series 03.flac")
        expect(rows.nth(3).locator(".batch-match-cell").last).to_contain_text("Demo Series 05.flac")
        expect(rows.locator("[role=combobox]")).to_have_count(0)
        if os.getenv("SYNC_BATCH_SCREENSHOTS"):page.screenshot(path=str(root.parent/"sync-batch-matching.png"),full_page=True)
        expect(page.locator(".batch-match .section-head > button").first).to_have_text("К проверке")
        expect(page.locator(".batch-match .section-head > button").first).to_have_class("secondary")
        page.get_by_role("button",name="К проверке").click()
        queue=page.locator(".batch-queue tbody tr")
        expect(queue).to_have_count(2)
        head=page.locator(".batch-queue-head")
        expect(page.locator(".batch-method-row").get_by_role("button",name="Анализ выбранных")).to_be_visible()
        heights=page.locator(".batch-method-row .batch-queue-actions button").evaluate_all("els=>els.map(e=>e.getBoundingClientRect().height)")
        assert max(heights)-min(heights)<1,heights
        expect(head.locator(".sync-method-options")).to_be_visible()
        expect(page.locator(".sync-method-help")).to_have_count(0)
        head.get_by_role("button",name="Автоматический").hover()
        expect(page.locator("#dub-tooltip")).to_contain_text("Спектральная перепроверка")
        gap=page.locator(".batch-method-row").bounding_box()["y"]-head.bounding_box()["y"]-head.bounding_box()["height"]
        assert gap<=12,gap
        expect(page.locator(".batch-method-row").get_by_role("button",name="Копировать Delay")).to_be_visible()
        expect(head.locator(".batch-total-progress")).to_have_text("0 / 2 · 0%")
        expect(page.locator(".batch-queue .queue-footer")).to_have_count(0)
        for width in [1920,1450,930]:
            page.set_viewport_size({"width":width,"height":920})
            assert page.evaluate("document.documentElement.scrollWidth<=innerWidth")
            if width>=1450:
                assert page.locator(".batch-table").evaluate("e=>e.scrollWidth<=e.clientWidth+1")
                assert queue.first.locator(".batch-detail-button").evaluate("e=>e.getBoundingClientRect().right<=e.closest('.batch-table').getBoundingClientRect().right")
            summary=head.locator(".batch-queue-summary")
            title=summary.locator("h2").bounding_box();meta=summary.locator(".section-heading-meta").bounding_box()
            assert abs(meta["y"]-title["y"]-title["height"]-4)<1,(title,meta)
            assert abs(meta["x"]-title["x"])<1,(title,meta)
        page.set_viewport_size({"width":1450,"height":920})

        page.locator(".batch-method-row").get_by_role("button",name="Копировать Delay").click()
        assert page.evaluate("window.__clipboard").splitlines()==["[Dub] Demo Series 01.flac\t—","[Dub] Demo Series 03.flac\t—"]
        page.get_by_role("button",name="Анализ выбранных").click()
        expect(queue.nth(0)).to_contain_text("45%")
        expect(queue.nth(0)).to_contain_text("Постоянный сдвиг")
        expect(queue.nth(1)).to_contain_text("45%")
        expect(queue.nth(1)).to_contain_text("Предварительный")
        expect(head.locator(".batch-total-progress")).to_have_text("2 / 2 · 100%")
        expect(queue.nth(1)).to_contain_text("≈")
        expect(queue.nth(0)).to_contain_text("91%")
        names=queue.first.locator(".batch-files")
        names.scroll_into_view_if_needed()
        page.wait_for_timeout(250)
        page.mouse.move(10,10)
        names.hover()
        expect(page.locator("#dub-tooltip strong")).to_have_text(["Оригинал","Сравниваемая дорожка"])
        if os.getenv("SYNC_BATCH_SCREENSHOTS"):page.screenshot(path=str(root.parent/"sync-batch-queue.png"),full_page=True)
        assert page.evaluate("window.__requests.filter(r=>r.cmd==='audio_sync_analyze').map(r=>[r.args.reference,r.args.target]).every(([a,b])=>a.includes('01')&&b.includes('01')||a.includes('03')&&b.includes('03'))")
        page.locator(".batch-method-row").get_by_role("button",name="Копировать Delay").click()
        assert page.evaluate("window.__clipboard").splitlines()==["[Dub] Demo Series 01.flac\t-994 мс","[Dub] Demo Series 03.flac\t≈ -569 мс"]
        page.locator(".batch-method-row").get_by_role("button",name="Передать в список задержек").click()
        expect(page.locator("textarea").first).to_have_value("-994\n-569")
        expect(page.locator(".line-gutter > div")).to_have_count(2)
        page.get_by_role("button",name="Очистить список",exact=True).click()
        expect(page.locator("#folder-delay-list")).to_have_value("")
        page.locator("#folder-delay-list").fill("-994\n-569\n-994\n—\n0")
        page.locator(".source-row input").fill("D:/folders")
        folder_queue=page.locator(".generic-queue tbody tr")
        expect(folder_queue).to_have_count(3)
        rebuild=page.locator(".generic-queue .queue-rebuild")
        clear=page.locator(".generic-queue .queue-clear")
        expect(rebuild).to_have_text("")
        expect(rebuild).to_have_attribute("data-tooltip","Сформировать очередь")
        a,b=rebuild.bounding_box(),clear.bounding_box()
        assert abs(a["width"]-b["width"])<1 and abs(a["height"]-b["height"])<1,(a,b)
        expect(folder_queue.nth(1)).to_contain_text("-569")
        expect(folder_queue.nth(0)).to_contain_text("Папка уже существует")
        centers=folder_queue.first.locator(".queue-engine > span, .queue-state > span").evaluate_all("els=>els.map(e=>{const r=e.getBoundingClientRect();return r.top+r.height/2})")
        assert abs(centers[0]-centers[1])<1,centers
        nav("Audio Sync")
        expect(queue).to_have_count(2)
        # Full report is shared with the single-file view, and belongs to the clicked pair.
        requests_before=page.evaluate("window.__requests.filter(r=>r.cmd==='audio_sync_analyze').length")
        queue.nth(0).locator(".batch-detail-button").click()
        dialog=page.get_by_role("dialog",name="Результат анализа")
        expect(dialog).to_be_visible()
        expect(dialog.locator(".sync-hero strong")).to_contain_text("994")
        expect(dialog.locator(".sync-table-row")).to_have_count(2)
        expect(dialog.locator(".sync-command-head")).to_have_count(0)
        transfer=dialog.get_by_role("button",name="Передать в список задержек")
        expect(transfer).to_be_visible()
        assert dialog.evaluate("e=>e.scrollHeight>e.clientHeight")
        transfer.scroll_into_view_if_needed()
        buttons=dialog.locator(".sync-transfer button")
        expect(buttons).to_have_count(3)
        a,b=[buttons.nth(i).bounding_box() for i in range(2)]
        assert (b["x"]-a["x"]-a["width"]>=11 if abs(a["y"]-b["y"])<1 else b["y"]-a["y"]-a["height"]>=11),(a,b)
        assert dialog.evaluate("e=>e.scrollTop>0")
        page.keyboard.press("Escape")
        expect(dialog).not_to_be_visible()
        queue.nth(1).locator(".batch-detail-button").click()
        expect(dialog.locator(".sync-hero strong")).to_contain_text("569")
        expect(dialog.locator(".sync-transfer button").first).to_be_enabled()
        expect(dialog.locator(".sync-table-row")).to_have_count(1)
        dialog.get_by_role("button",name="Закрыть результат анализа").click()
        expect(dialog).not_to_be_visible()
        assert page.evaluate("window.__requests.filter(r=>r.cmd==='audio_sync_analyze').length")==requests_before
        # Manual spectral retry must affect only the doubtful row.
        page.get_by_role("button",name="Снять сомнительные (1)").click()
        expect(queue.nth(0).locator("input[type=checkbox]")).to_be_checked()
        expect(queue.nth(1).locator("input[type=checkbox]")).not_to_be_checked()
        page.get_by_role("button",name="Выбрать сомнительные (1)").click()
        expect(queue.nth(0).locator("input[type=checkbox]")).not_to_be_checked()
        expect(queue.nth(1).locator("input[type=checkbox]")).to_be_checked()
        page.get_by_role("button",name="Снять сомнительные (1)").click()
        expect(queue.nth(1).locator("input[type=checkbox]")).not_to_be_checked()
        page.get_by_role("button",name="Выбрать сомнительные (1)").click()
        method=head.locator(".sync-method-options")
        expect(method.get_by_role("button",name="Автоматический")).to_have_attribute("aria-pressed","true")
        method.get_by_role("button",name="Спектральный",exact=True).click()
        expect(method.get_by_role("button",name="Спектральный")).to_have_attribute("aria-pressed","true")
        page.locator(".batch-method-row").get_by_role("button",name="Анализ выбранных").click()
        expect(queue.nth(1)).to_contain_text("Спектральный")
        expect(queue.nth(1)).to_contain_text("≈ +80")
        expect(queue.nth(1)).to_contain_text("Непостоянный сдвиг")
        expect(queue.nth(0)).to_contain_text("994")
        queue.nth(1).locator(".batch-detail-button").click()
        expect(dialog.locator(".sync-hero")).to_contain_text("Основной сдвиг")
        expect(dialog.locator(".sync-transfer")).to_have_count(0)
        dialog.get_by_role("button",name="Закрыть результат анализа").click()
        page.locator(".batch-method-row").get_by_role("button",name="Копировать Delay").click()
        assert page.evaluate("window.__clipboard").splitlines()==["[Dub] Demo Series 01.flac\t-994 мс","[Dub] Demo Series 03.flac\t—"]
        assert page.evaluate("window.__requests.filter(r=>r.cmd==='audio_sync_analyze').slice(-1)[0].args.method")=="spectral"
        assert page.evaluate("window.__requests.filter(r=>r.cmd==='audio_sync_analyze').length")==requests_before+1
        page.evaluate("window.zeroDelay=true")
        page.locator(".batch-method-row").get_by_role("button",name="Анализ выбранных").click()
        expect(queue.nth(1)).to_contain_text("Постоянный сдвиг")
        page.locator(".batch-method-row").get_by_role("button",name="Копировать Delay").click()
        assert page.evaluate("window.__clipboard").splitlines()==["[Dub] Demo Series 01.flac\t-994 мс","[Dub] Demo Series 03.flac\t0 мс"]
        page.locator(".batch-method-row").get_by_role("button",name="Передать в список задержек").click()
        expect(page.locator("#folder-delay-list")).to_have_value("-994")
        page.evaluate("window.zeroDelay=false")
        nav("Audio Sync")
        page.get_by_role("tab",name="Простое сравнение").click()
        expect(page.locator("#sync-reference")).to_have_value("D:/simple.flac")
        page.get_by_role("tab",name="Пакетное сравнение").click()
        expect(queue).to_have_count(2)
        page.get_by_role("tab",name="Сопоставление").click()
        rows.nth(3).locator(".batch-match-cell").last.click()
        page.get_by_role("button",name="Файл выше",exact=True).click()
        page.get_by_role("button",name="Файл выше",exact=True).click()
        expect(rows.nth(1)).to_contain_text("Demo Series 05.flac")
        expect(rows.nth(1)).to_contain_text("Номер серии отличается")
        rows.nth(3).locator(".batch-match-cell").last.click()
        page.get_by_role("button",name="Файл выше",exact=True).click()
        expect(rows.nth(2)).to_contain_text("Demo Series 03.flac")
        expect(rows.nth(1).locator(".batch-match-cell").first).to_contain_text("Demo Series - 02")
        page.get_by_role("button",name="К проверке").click()
        expect(queue).to_have_count(3)
        page.get_by_role("button",name="Анализ выбранных").click()
        expect(queue.nth(0)).to_contain_text("45%")
        page.get_by_role("button",name="Остановить").click()
        expect(queue.nth(0)).to_contain_text("Отменено")
        expect(queue.nth(1)).to_contain_text("Ожидание")
        page.locator(".batch-method-row").get_by_role("button",name="Передать в список задержек").click()
        expect(page.locator("#folder-delay-list")).to_have_value("—\n—\n—")
        expect(folder_queue).to_have_count(0)
        nav("Audio Sync")
        page.get_by_role("tab",name="Сопоставление").click()
        rows.nth(1).locator(".batch-match-cell").last.click()
        page.get_by_role("button",name="Удалить файл",exact=True).click()
        expect(rows.nth(1).locator(".batch-match-cell").last).to_have_text("2—")
        expect(rows.nth(2)).to_contain_text("Demo Series 03.flac")
        rows.nth(0).locator(".batch-match-cell").first.click()
        page.get_by_role("button",name="Файл ниже",exact=True).click()
        expect(rows.nth(1).locator(".batch-match-cell").first).to_contain_text("Demo Series - 01")
        page.get_by_role("button",name="В начало списка",exact=True).click()
        expect(rows.nth(0).locator(".batch-match-cell").first).to_contain_text("Demo Series - 01")
        nav("Другие операции")
        expect(page.get_by_role("button",name="Собрать файлы",exact=True)).to_be_visible()
        nav("MKV Merge")
        page.locator("#mux-source-video").fill("D:/many")
        page.get_by_role("button",name="Загрузить по пути").click()
        expect(page.locator(".mux-video-scroll tbody tr")).to_have_count(13)
        expect(page.get_by_role("button",name="Инфо о видео 01.mkv")).to_be_enabled()
        expect(page.locator(".mux-meta-status").first).to_be_visible()
        page.get_by_role("button",name="Инфо о видео 01.mkv").click()
        expect(page.locator(".video-info-dialog")).to_be_visible()
        page.get_by_role("button",name="Закрыть информацию о видео").click()
        expect(page.get_by_role("button",name="Повторить").first).to_be_visible()
        expect(page.get_by_role("button",name="Инфо о видео 02.mkv")).to_be_enabled()
        widths=[]
        for w in [1450,950,1250]:
            page.set_viewport_size({"width":w,"height":920})
            widths.append(page.locator(".sidebar").bounding_box()["width"])
        assert widths==[252,252,252],widths
        nav("Настройки")
        sw=page.get_by_role("switch")
        expect(sw).to_have_count(1)
        sw.click();expect(sw).to_be_checked()
        page.get_by_role("tab",name="Аудио").click()
        expect(sw).to_have_count(5)
        page.locator(".sidebar-version").click()
        expect(page.locator(".history-release.current")).to_contain_text("v"+__import__("json").loads((root/"package.json").read_text(encoding="utf8"))["version"])
        expect(page.locator(".history-release.current .history-kind").first).to_be_visible()
        assert page.locator(".history-item > span:last-child").evaluate_all("els=>els.every(e=>!e.textContent.startsWith('['))")
        assert page.locator(".history-release.current").evaluate("e=>getComputedStyle(e,'::before').animationName")!="none"
        page.emulate_media(reduced_motion="reduce")
        assert page.locator(".history-release.current").evaluate("e=>getComputedStyle(e,'::before').animationName")=="none"
        page.emulate_media(reduced_motion="no-preference")
        delta=page.locator(".history-release").first.evaluate("""e=>{const p=getComputedStyle(e,'::before'),l=e.parentElement.getBoundingClientRect().left+1;return e.getBoundingClientRect().left+parseFloat(getComputedStyle(e).borderLeftWidth)+parseFloat(p.left)-l}""")
        assert abs(delta)<.5,delta
        directories=page.evaluate("Object.fromEntries(['reference','target'].map(k=>[k,localStorage.getItem('dub.sync.folder.batch.'+k)]))")
        assert directories["reference"] and directories["target"] and directories["reference"]!=directories["target"]
        page.reload()
        nav("Audio Sync")
        page.get_by_role("tab",name="Пакетное сравнение").click()
        for label, expected in [("Оригиналы",directories["reference"]),("Сравниваемые дорожки",directories["target"])]:
            expect(page.get_by_role("button",name="Файлы — "+label,exact=True)).to_have_count(0)
            page.get_by_role("button",name="Папка — "+label,exact=True).click()
            assert page.evaluate("window.__requests.filter(r=>r.cmd==='plugin:dialog|open').at(-1).args.options.directory") is True
            assert page.evaluate("window.__requests.filter(r=>r.cmd==='plugin:dialog|open').at(-1).args.options.defaultPath")==expected
        assert not errors,errors
        print("PASS: Batch matching, missing series, manual pairing, progress/results, cancellation, MKV incremental load, sidebar, switches, history")
        browser.close()
finally:
    server.terminate();server.wait(timeout=10)
