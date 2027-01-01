"""Production UI regression for Audio Sync with mocked IPC; native decoding tested in Rust."""
from pathlib import Path
exec(Path(__file__).with_name('test-ui.py').read_text(encoding='utf-8').split('server=subprocess.Popen',1)[0])
init=init.replace("if(cmd==='load_settings')", """
 if(cmd==='audio_sync_streams'){
   await new Promise(r=>setTimeout(r,80));
   if(args.path.includes('broken'))throw new Error('No audio');
   return [{index:2,label:'#2 · Japanese · FLAC'},{index:3,label:'#3 · Russian · AAC'}];
 }
 if(cmd==='audio_sync_analyze'){
   await new Promise(r=>setTimeout(r,240));
   if(window.syncMode==='sparse')return {status:'constant',delay_ms:-995,before_delay_ms:-995,tempo:1,fps:null,linearity:null,score:.8233,precision_ms:5,spread_ms:7,reference_ms:1414970,target_ms:1416977,points:[
    [73440,-995,.91,true],[179120,null,.63,false],[284760,null,.45,false],[390440,-995,.93,true],[496120,null,.79,false],[601800,-1000,.79,false],[707480,-995,.81,true],[813120,-993,.72,true],[918800,-993,.89,true],[1024480,-993,.81,true],[1130160,null,.58,false],[1235840,-1000,.70,false],[1341480,-988,.85,true]
   ].map(([time_ms,delay,score,fine])=>({time_ms,delay_ms:delay??0,score,fine,accepted:delay!==null}))};
   if(['outlier','provisional'].includes(window.syncMode)){
     const confirmed=window.syncMode==='outlier';
     return {status:confirmed?'constant':'uncertain',delay_ms:confirmed?-994:null,provisional_delay_ms:confirmed?null:-994,before_delay_ms:confirmed?-994:null,tempo:confirmed?1:null,fps:null,score:.77,precision_ms:confirmed?5:null,spread_ms:31,reference_ms:1415970,target_ms:1416977,points:[
      [73440,-998,.95,true],[179160,null,.51,false],[284880,110797,.63,false],[390600,-994,.66,true],[496320,-994,.81,true],[602040,-1003,.69,false],[707760,null,.55,false],[813440,-994,.51,true],[919160,-1003,.94,false],[1024880,-991,.71,true],[1130600,null,.53,false],[1236320,-963,.68,false],[1342040,-990,.95,true]
     ].map(([time_ms,delay,score,fine],i)=>({time_ms,delay_ms:delay??0,score,fine,accepted:delay!==null&&i!==2,outlier:i===2}))};
   }
   if(window.syncMode==='waveform')return {status:'constant',delay_ms:-994,provisional_delay_ms:null,stereo_recovery:true,before_delay_ms:-994,tempo:1,fps:null,linearity:null,score:.85,precision_ms:5,spread_ms:6,reference_ms:1415970,target_ms:1416977,points:[
    {time_ms:73480,delay_ms:-997,score:.988,fine:true,accepted:true},
    {time_ms:1130960,delay_ms:-992,score:.86,fine:true,accepted:true,waveform:true,previous_delay_ms:-15680},
    {time_ms:1342440,delay_ms:-990,score:.968,fine:true,accepted:true}
   ]};
   if(window.syncMode==='cut-model')return {method:'spectral',status:'variable',delay_ms:null,provisional_delay_ms:null,before_delay_ms:null,tempo:null,fps:null,linearity:null,score:.88,precision_ms:null,spread_ms:40,reference_ms:1422000,target_ms:1418000,points:[{time_ms:8000,delay_ms:70,score:.9,fine:false,accepted:true},{time_ms:500000,delay_ms:70,score:.9,fine:false,accepted:true},{time_ms:800000,delay_ms:110,score:.9,fine:false,accepted:true},{time_ms:1300000,delay_ms:110,score:.9,fine:false,accepted:true}]};
   if(window.syncMode==='fps-spectral')return {method:'spectral',spectral_attempted:true,status:'drift',delay_ms:-3040,before_delay_ms:-3030,tempo:1000/1001,fps:'24 → 23.976',linearity:.9998,score:.88,precision_ms:20,spread_ms:10,reference_ms:1650000,target_ms:1651300,points:[{time_ms:8000,delay_ms:-3022,score:.9,fine:false,accepted:true},{time_ms:825000,delay_ms:-2206,score:.9,fine:false,accepted:true},{time_ms:1608000,delay_ms:-1424,score:.9,fine:false,accepted:true}]};
   if(window.syncMode==='drift')return {status:'drift',delay_ms:1441,before_delay_ms:1452,tempo:1.0073949,fps:null,linearity:.9998,score:.89,precision_ms:5,spread_ms:5,reference_ms:95000,target_ms:92000,points:[{time_ms:10000,delay_ms:1378,score:.91,fine:true,accepted:true},{time_ms:50000,delay_ms:1082,score:.87,fine:true,accepted:true}]};
   if(window.syncMode==='uncertain')return {status:'uncertain',delay_ms:null,before_delay_ms:null,tempo:null,fps:null,score:0,precision_ms:null,spread_ms:null,reference_ms:95000,target_ms:92000,points:[]};
   if(window.syncMode==='zero')return {status:'constant',delay_ms:-0,before_delay_ms:0,tempo:1,fps:null,linearity:null,score:.98,precision_ms:1,spread_ms:0,reference_ms:95000,target_ms:95000,points:[{time_ms:10000,delay_ms:0,score:.98,fine:true,accepted:true}]};
   return {status:'constant',delay_ms:1452,before_delay_ms:1452,tempo:1,fps:null,score:.89,precision_ms:1,spread_ms:2,reference_ms:95000,target_ms:92000,points:[{time_ms:10000,delay_ms:1452,score:.91,fine:true,accepted:true},{time_ms:50000,delay_ms:1451,score:.87,fine:true,accepted:true}]};
 }
 if(cmd==='cancel_tasks')return null;
 if(cmd==='load_settings')""")
server=subprocess.Popen(["node",str(root/"node_modules/vite/bin/vite.js"),"preview","--host","127.0.0.1","--port","4178","--strictPort"],cwd=root,stdout=subprocess.DEVNULL,stderr=subprocess.DEVNULL)
try:
    for _ in range(80):
        try:
            urllib.request.urlopen("http://127.0.0.1:4178",timeout=1); break
        except Exception:time.sleep(.1)
    with sync_playwright() as p:
        browser=p.chromium.launch(executable_path=os.environ.get("CHROMIUM_PATH","/usr/bin/chromium"),headless=True,args=["--no-sandbox","--disable-background-networking","--disable-component-update","--disable-sync","--disable-breakpad","--disable-crash-reporter","--proxy-server=http://127.0.0.1:9","--proxy-bypass-list=127.0.0.1;localhost"])
        page=browser.new_page(viewport={"width":1240,"height":850},reduced_motion="reduce")
        errors=[];page.on("pageerror",lambda e:errors.append(str(e)))
        page.add_init_script(init)
        page.goto("http://127.0.0.1:4178")
        page.locator(".sidebar").get_by_role("button",name="Audio Sync",exact=True).click()
        analyze=page.get_by_role("button",name="Анализ",exact=True)
        expect(page.locator(".sync-actions .form-informer")).to_have_count(0)
        expect(page.locator(".sync-actions .sync-method-options")).to_be_visible()
        page.locator(".sync-actions .sync-method-options").get_by_role("button",name="Автоматический").hover()
        expect(page.locator("#dub-tooltip")).to_contain_text("Спектральная перепроверка")
        expect(analyze).to_be_disabled()
        page.locator("#sync-reference").fill("D:/original.mkv")
        page.locator("#sync-target").fill("D:/dub.mka")
        expect(analyze).to_be_enabled()
        page.evaluate("window.__nextDialog='D:/original.mkv'")
        page.locator(".sync-input").nth(0).locator("button").first.click()
        page.evaluate("window.__nextDialog='E:/dub/dub.mka'")
        page.locator(".sync-input").nth(1).locator("button").first.click()
        page.evaluate("window.__nextDialog=null")
        page.locator(".sync-input").nth(0).locator("button").first.click()
        assert page.evaluate("window.__requests.filter(r=>r.cmd==='plugin:dialog|open').at(-1).args.options.defaultPath")=="D:/"
        page.locator(".sync-input").nth(1).locator("button").first.click()
        assert page.evaluate("window.__requests.filter(r=>r.cmd==='plugin:dialog|open').at(-1).args.options.defaultPath")=="E:/dub/"
        expect(analyze).to_be_enabled()
        # A fresh app load must use the correct side's directory, not the native last-used directory.
        page.reload()
        page.locator(".sidebar").get_by_role("button",name="Audio Sync",exact=True).click()
        for index, expected in [(0,"D:/"),(1,"E:/dub/"),(0,"D:/")]:
            page.locator(".sync-input").nth(index).locator("button").first.click()
            assert page.evaluate("window.__requests.filter(r=>r.cmd==='plugin:dialog|open').at(-1).args.options.defaultPath")==expected
        page.locator("#sync-reference").fill("D:/original.mkv")
        page.locator("#sync-target").fill("E:/dub/dub.mka")
        expect(analyze).to_be_enabled()

        page.get_by_role("combobox",name="Аудиодорожка — Сравниваемая дорожка").click()
        page.get_by_role("option",name="#3 · Russian · AAC").click()
        color=analyze.evaluate("(e)=>getComputedStyle(e).backgroundColor")
        analyze.click()
        expect(page.get_by_role("button",name="Отменить")).to_be_visible()
        assert page.locator(".sync-analyze").evaluate("(e)=>getComputedStyle(e).opacity")== "1"
        assert page.locator(".sync-analyze").evaluate("(e)=>getComputedStyle(e).backgroundColor")==color
        expect(page.locator(".sync-hero strong")).to_contain_text("1")
        expect(page.locator(".sync-table-row")).to_have_count(2)
        assert page.evaluate("window.__requests.find(r=>r.cmd==='audio_sync_analyze').args.targetStream")==3
        expect(page.locator(".sync-command-head")).to_have_count(0)
        for w in [930,1240,1920]:
            page.set_viewport_size({"width":w,"height":850})
            assert page.locator("main").evaluate("(e)=>e.scrollWidth<=e.clientWidth+1"),w
            transfer=page.locator(".sync-transfer button")
            assert transfer.count()==3
            assert abs(transfer.first.bounding_box()["x"]-page.locator(".sync-transfer").bounding_box()["x"])<2,w
            a,b=[transfer.nth(i).bounding_box() for i in range(2)]
            assert (b["x"]-a["x"]-a["width"]>=11 if abs(a["y"]-b["y"])<1 else b["y"]-a["y"]-a["height"]>=11),(w,a,b)
        page.get_by_role("button",name="Карта расхождений").click()
        expect(page.locator(".heat-track")).to_be_visible()
        assert page.locator(".heat-track").bounding_box()["height"]==150
        page.get_by_role("button",name="График",exact=True).click()
        page.get_by_role("button",name="Приблизить замеры").click()
        expect(page.get_by_role("button",name="Показать ноль")).to_be_visible()
        page.get_by_role("button",name="Показать ноль").click()
        page.locator(".sync-dot").first.hover()
        plot=page.locator(".sync-plot").bounding_box()
        page.mouse.move(plot["x"]+plot["width"]*.4,plot["y"]+plot["height"]*.65)
        chart_tip=page.locator(".sync-chart-tooltip")
        expect(chart_tip).to_be_visible()
        first=chart_tip.bounding_box()
        page.mouse.move(plot["x"]+plot["width"]*.6,plot["y"]+plot["height"]*.65)
        page.wait_for_timeout(80)
        second=chart_tip.bounding_box()
        assert second["x"]>first["x"]+20
        page.locator(".sync-dot").first.hover()

        expect(page.get_by_role("tooltip")).to_contain_text("Корреляция")
        page.get_by_role("button",name="Передать в список задержек").click()
        entry=page.locator("textarea").first
        expect(entry).to_have_value("+1452")
        entry.fill("+1452\n-123")
        page.locator(".sidebar").get_by_role("button",name="Audio Sync",exact=True).click()
        page.get_by_role("button",name="Передать в список задержек").click()
        expect(entry).to_have_value("+1452")
        page.locator(".sidebar").get_by_role("button",name="Audio Sync",exact=True).click()
        page.evaluate("window.syncMode='zero'")
        analyze.click()
        expect(page.locator(".sync-hero strong")).to_have_text("0 мс")
        page.get_by_role("button",name="Передать в список задержек").click()
        expect(page.locator("#folder-delay-list")).to_have_value("")
        page.locator(".sidebar").get_by_role("button",name="Audio Sync",exact=True).click()
        page.get_by_role("button",name="Очистить всё").click()
        expect(page.locator("#sync-reference")).to_have_value("")
        expect(page.locator("#sync-target")).to_have_value("")
        expect(page.locator(".sync-result")).to_have_count(0)
        page.locator("#sync-reference").fill("D:/original.mkv")
        page.locator("#sync-target").fill("D:/dub.mka")
        expect(analyze).to_be_enabled()
        page.evaluate("window.syncMode='sparse'")
        analyze.click()
        expect(page.locator(".sync-hero strong")).to_contain_text("995")
        expect(page.get_by_text("Постоянный сдвиг",exact=True)).to_be_visible()
        expect(page.get_by_text("9 из 13 · охват 90%",exact=True)).to_be_visible()
        expect(page.locator(".sync-table-row")).to_have_count(13)
        assert page.get_by_text("Не подтверждён",exact=True).count()==4
        expect(page.get_by_role("button",name="Передать в список задержек")).to_be_enabled()
        for mode in ["outlier","provisional"]:
            page.evaluate("mode=>window.syncMode=mode",mode)
            analyze.click()
            expect(page.locator(".sync-hero strong")).to_contain_text("994")
            expect(page.locator(".sync-dot.outlier")).to_have_count(1)
            expect(page.locator(".sync-constant-model")).to_have_count(1)
            expect(page.locator(".sync-speed-model")).to_have_count(0)
            expect(page.locator(".sync-residual-dot")).to_have_count(9)
            assert page.locator(".sync-plot polyline").get_attribute("points").count(" ")==8
            page.locator(".sync-dot.outlier").hover()
            expect(page.get_by_role("tooltip")).to_contain_text("797")
            expect(page.locator(".sync-transfer")).to_have_count(1)
        page.evaluate("window.syncMode='waveform'")
        analyze.click()
        expect(page.locator(".sync-hero strong")).to_contain_text("994")
        expect(page.get_by_text("Форма волны",exact=True)).to_be_visible()
        expect(page.get_by_text("Дополнительная проверка:",exact=False)).to_be_visible()
        page.locator(".sync-dot").nth(1).hover()
        expect(page.get_by_role("tooltip")).to_contain_text("Первичный замер:")
        expect(page.get_by_role("button",name="Передать в список задержек")).to_be_enabled()
        page.evaluate("window.syncMode='drift'")
        analyze.click()
        expect(page.get_by_text("Нестандартный темп",exact=True)).to_be_visible()
        expect(page.get_by_text("R² 0.9998",exact=False)).to_be_visible()
        expect(page.get_by_role("button",name="Передать в список задержек")).to_be_enabled()
        page.evaluate("window.syncMode='fps-spectral'")
        analyze.click()
        expect(page.get_by_text("24 → 23.976",exact=True)).to_be_visible()
        expect(page.get_by_text("atempo 0.9990010",exact=False)).to_be_visible()
        expect(page.get_by_text("Изменение скорости подтверждено независимыми спектральными замерами",exact=False)).to_be_visible()
        expect(page.locator('.sync-hero strong')).to_contain_text('3 040')
        expect(page.locator('.sync-constant-model')).to_have_count(1)
        expect(page.locator('.sync-speed-model')).to_have_count(1)
        expect(page.locator('.sync-residual-line')).to_have_count(1)
        expect(page.locator('.sync-residual-dot')).to_have_count(3)
        assert page.locator('.sync-speed-model').get_attribute('y1')!=page.locator('.sync-speed-model').get_attribute('y2')
        page.evaluate("window.syncMode='cut-model'")
        analyze.click()
        expect(page.get_by_text('Перепады между замерами',exact=False)).to_be_visible()
        expect(page.locator('.sync-constant-model')).to_have_count(0)
        expect(page.locator('.sync-speed-model')).to_have_count(0)
        expect(page.locator('.sync-residual-dot')).to_have_count(3)
        expect(page.locator('.sync-residual-heading small')).to_contain_text('40')
        # Hover anywhere within the plot with no delayed global tooltip.
        residual=page.locator('.sync-residual-plot')
        residual.scroll_into_view_if_needed()
        rect=residual.bounding_box()
        page.mouse.move(rect['x']+rect['width']*800000/1422000,rect['y']+rect['height']*.8)
        tip=residual.locator('.sync-residual-tooltip')
        expect(tip).to_be_visible(timeout=250)
        expect(tip).to_contain_text('00:13:20.000')
        expect(tip).to_contain_text('+40 мс')
        expect(residual.locator('.sync-crosshair')).to_be_visible()
        expect(residual.locator('.sync-residual-dot.active')).to_have_count(1)
        pos=tip.bounding_box()
        assert pos['y']<rect['y'] and pos['y']>=0 and pos['x']>=rect['x'],(pos,rect)
        page.mouse.move(rect['x']+rect['width']*1300000/1422000,rect['y']+rect['height']*.8)
        expect(tip).to_contain_text('00:21:40.000',timeout=250)
        page.mouse.move(10,10)
        expect(tip).to_have_count(0,timeout=250)
        residual.locator('.sync-residual-dot').first.focus()
        expect(tip).to_be_visible(timeout=250)
        expect(tip).to_contain_text('00:08:20.000')
        page.locator('.sync-plot .sync-dot').first.focus()
        expect(tip).to_have_count(0)
        page.evaluate("window.syncMode='uncertain'")
        analyze.click()
        expect(page.locator(".sync-hero strong")).to_contain_text("Не определена")
        expect(page.locator(".sync-transfer")).to_have_count(0)
        page.locator("#sync-target").fill("D:/broken.mka")
        expect(page.locator(".sync-error")).to_contain_text("No audio")
        expect(analyze).to_be_disabled()
        page.locator("#sync-target").fill("D:/good.mka")
        expect(analyze).to_be_enabled()
        for _ in range(10):
            page.locator(".sidebar").get_by_role("button",name="MKV Merge",exact=True).click()
            page.locator(".sidebar").get_by_role("button",name="Audio Sync",exact=True).click()
        expect(page.locator("#sync-reference")).to_have_value("D:/original.mkv")
        header_positions=[]
        for name in ["Audio Sync","MKV Merge","Метаданные","Пакетная задержка"]:
            page.locator(".sidebar").get_by_role("button",name=name,exact=True).click()
            expect(page.locator(".heading h1")).to_be_visible()
            header_positions.append(page.locator(".heading h1").bounding_box())
        assert all(abs(q["y"]-header_positions[0]["y"])<1 and abs(q["x"]-header_positions[0]["x"])<1 and abs(q["height"]-header_positions[0]["height"])<1 for q in header_positions),header_positions
        version_button=page.locator(".sidebar-version")
        settings_button=page.locator(".sidebar").get_by_role("button",name="Настройки",exact=True)
        expect(page.locator(".tool-health")).to_have_count(0)
        expect(page.locator(".sidebar-divider")).to_have_count(1)
        def geometry():
            return version_button.evaluate("""e=>({height:e.getBoundingClientRect().height, width:e.getBoundingClientRect().width, font:getComputedStyle(e).fontSize, text:e.querySelector('span').getBoundingClientRect().toJSON()})""")
        # Hover itself scrolls an offscreen sidebar item into view in Chromium.
        version_button.scroll_into_view_if_needed()
        normal=geometry()
        assert abs(normal["height"]-settings_button.bounding_box()["height"])<1
        assert abs(normal["width"]-settings_button.bounding_box()["width"])<1
        assert normal["font"]==settings_button.evaluate("e=>getComputedStyle(e).fontSize")
        version_button.hover()
        assert normal==geometry(),(normal,geometry())
        divider=page.locator(".sidebar-divider").bounding_box()
        settings=settings_button.bounding_box()
        assert abs(divider["y"]-(settings["y"]+settings["height"])-12)<1
        assert abs(version_button.bounding_box()["y"]-(divider["y"]+divider["height"])-12)<1
        version_button.click()
        assert normal==geometry(),(normal,geometry())
        expect(page.get_by_role("heading",name="История обновлений",exact=True)).to_be_visible()
        expect(page.locator(".history-release").first).to_contain_text("v"+__import__("json").loads((root/"package.json").read_text(encoding="utf8"))["version"])
        expect(page.locator(".history-release.current")).to_have_count(1)
        assert page.locator(".history-release").count()>=20
        titles=page.locator(".history-release h2").all_text_contents()
        assert len(titles)==page.locator(".history-release").count()
        assert all(t and t[0].isupper() for t in titles),titles
        expect(page.locator(".history-release").filter(has_text="v0.3.10")).to_contain_text("Новый раздел")
        page.reload()
        page.locator(".sidebar").get_by_role("button",name="Пакетная задержка",exact=True).click()
        page.get_by_role("button",name="Создать папки из списка").click()
        expect(page.locator("textarea").first).to_have_value("")
        page.locator(".sidebar").get_by_role("button",name="Метаданные",exact=True).click()
        page.get_by_role("button",name="Переименование дорожек",exact=True).click()
        expect(page.locator("textarea").first).to_have_value("")
        assert not errors,errors
        print("PASS: Audio Sync inputs, stream selection, IPC, results, uncertain state, widths, navigation")
        browser.close()
finally:
    server.terminate();server.wait(timeout=10)
