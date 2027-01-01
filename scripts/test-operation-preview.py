"""Regression: the shared queue stays inspectable before operation settings are entered."""
from pathlib import Path
exec(Path(__file__).with_name('test-ui.py').read_text(encoding='utf8').split('server=subprocess.Popen',1)[0])
server=subprocess.Popen(["node",str(root/"node_modules/vite/bin/vite.js"),"preview","--host","127.0.0.1","--port","4190","--strictPort"],cwd=root,stdout=subprocess.DEVNULL,stderr=subprocess.DEVNULL)
try:
    for _ in range(80):
        try:
            urllib.request.urlopen("http://127.0.0.1:4190",timeout=1)
            break
        except Exception:
            time.sleep(.1)
    with sync_playwright() as p:
        browser=p.chromium.launch(executable_path=os.getenv("CHROMIUM_PATH","/usr/bin/chromium"),headless=True,args=["--no-sandbox","--disable-background-networking"])
        page=browser.new_page(viewport={"width":1450,"height":920})
        page.add_init_script(init+"\nlocalStorage.setItem('dub-tab-motion','off');")
        page.goto("http://127.0.0.1:4190")
        page.locator(".sidebar").get_by_role("button",name="Звуковые дорожки",exact=True).click()
        page.get_by_role("button",name="Флаги default",exact=True).click()
        page.get_by_role("textbox",name="Источник",exact=True).fill("D:/episodes")
        queue=page.locator(".generic-queue")
        expect(queue.locator("tbody tr")).to_have_count(2)
        expect(queue.locator(".queue-run").first).to_be_disabled()
        expect(page.locator(".form-informer-neutral")).to_contain_text("ID = флаг")
        queue.locator(".mux-job-info").first.click()
        expect(page.get_by_role("dialog",name="Дорожки файла")).to_be_visible()
        page.get_by_role("button",name="Закрыть",exact=True).click()
        page.locator("#default-flags").fill("1=1")
        expect(queue.locator(".queue-run").first).to_be_enabled()
        page.locator("#default-flags").fill("1=2")
        expect(queue.locator("tbody tr")).to_have_count(2)
        expect(queue.locator(".queue-run").first).to_be_disabled()
        page.get_by_role("button",name="Порядок и параметры",exact=True).click()
        page.get_by_role("textbox",name="Источник",exact=True).fill("D:/episodes")
        expect(queue.locator("tbody tr")).to_have_count(2)
        expect(queue.locator(".queue-run").first).to_be_disabled()
        expect(page.locator(".form-informer-neutral")).to_contain_text("параметр дорожек")
        page.get_by_placeholder("0,1,3,4,2,5,6").fill("0,1")
        expect(queue.locator(".queue-run").first).to_be_enabled()
        expect(page.locator(".alert.error")).to_have_count(0)
        # FPS shares the processing queue pattern: structured paths, compact
        # engine badge, fixed right columns and a flexible filename column.
        page.locator(".sidebar").get_by_role("button",name="FPS аудио",exact=True).click()
        source="D:/test/"+("Long filename "*15)+"source.ac3"
        page.get_by_role("textbox",name="Источник",exact=True).fill(source)
        expect(queue.locator("tbody tr")).to_have_count(1)
        row=queue.locator("tbody tr").first
        expect(row.locator(".queue-engine .engine")).to_be_visible()
        assert row.locator(".queue-engine .engine").evaluate("e=>getComputedStyle(e).backgroundColor")!="rgba(0, 0, 0, 0)"
        for width in [1920,1450,1000]:
            page.set_viewport_size({"width":width,"height":920})
            engine=row.locator(".queue-engine").bounding_box()
            state=row.locator(".queue-state").bounding_box()
            action=row.locator(".action-col").bounding_box()
            name=row.locator(".filename").bounding_box()
            expected=(150,170) if width>1050 else (126,140)
            assert abs(engine["width"]-expected[0])<2 and abs(state["width"]-expected[1])<2,(engine,state)
            assert abs(name["x"]+name["width"]-engine["x"])<2
            assert abs(state["x"]+state["width"]-action["x"])<2
            assert row.locator(".filename strong").evaluate("e=>e.scrollWidth>e.clientWidth")
            assert queue.locator(".table-wrap").evaluate("e=>e.scrollWidth<=e.clientWidth+1")
        page.set_viewport_size({"width":1450,"height":920})
        row.locator(".filename").hover()
        expect(page.locator("#dub-tooltip strong")).to_have_text(["Исходный","Результат"])
        expect(page.locator("#dub-tooltip")).to_contain_text(source)
        # Wide bitrate/format fields, compact FPS controls; manual mode wraps only at narrow sizes.
        def assert_fps_grid(has_bitrate=True, manual=False):
            for width in [1920,1450,1240,1000,930]:
                page.set_viewport_size({"width":width,"height":920})
                row=page.locator(".fps-row")
                fields=row.locator("> .field .select-trigger")
                assert fields.count()==(5 if manual else 4 if has_bitrate else 3)
                boxes=[f.bounding_box() for f in fields.all()]
                fmt,src,target=boxes[0],boxes[-2],boxes[-1]
                swap=row.locator(".icon-button").bounding_box()
                outer=row.bounding_box()
                assert abs(target["y"]-swap["y"])<1 and abs(target["height"]-swap["height"])<1
                assert abs(swap["x"]+swap["width"]-outer["x"]-outer["width"])<1
                assert all(abs(b["height"]-swap["height"])<1 for b in boxes)
                if width>1100 or not manual:
                    assert all(abs(b["y"]-swap["y"])<1 for b in boxes), (width,boxes,swap)
                    assert fmt["width"]>src["width"] and abs(src["width"]-target["width"])<1
                    if has_bitrate:
                        assert boxes[1]["width"]>src["width"]
                else:
                    assert abs(fmt["y"]-boxes[2]["y"])<1 and fmt["y"]<src["y"]
                assert all(b["x"]>=outer["x"]-1 and b["x"]+b["width"]<=outer["x"]+outer["width"]+1 for b in boxes)
                assert row.evaluate("e=>e.scrollWidth<=e.clientWidth+1")
            page.set_viewport_size({"width":1450,"height":920})
        assert_fps_grid()
        # Default preservation, explicit manual mode and lossless visibility.
        def choose_option(label,value):
            page.get_by_role("combobox",name=label,exact=True).click()
            page.get_by_role("option",name=value,exact=True).click()
        expect(page.get_by_role("combobox",name="Режим битрейта")).to_have_text("Как в оригинале")
        choose_option("Формат результата","AC3 · Dolby Digital")
        choose_option("Режим битрейта","Указать вручную")
        choose_option("Битрейт, кбит/с","448 кбит/с")
        assert_fps_grid(manual=True)
        expect(queue.locator(".queue-run").first).to_be_enabled()
        page.wait_for_timeout(350)
        request=page.evaluate("window.__requests.filter(r=>r.cmd==='scan_tool').slice(-1)[0].args.request")
        assert request['fps_bitrate_mode']=='manual' and request['fps_bitrate']==448,request
        choose_option("Формат результата","FLAC · без потерь")
        expect(page.get_by_role("combobox",name="Режим битрейта")).to_have_count(0)
        assert_fps_grid(has_bitrate=False)
        choose_option("Формат результата","Автоматически")
        expect(page.get_by_role("combobox",name="Режим битрейта")).to_have_text("Как в оригинале")
        choose_option("Режим битрейта","Автоматический")
        expect(queue.locator(".queue-run").first).to_be_enabled()
        page.wait_for_timeout(350)
        request=page.evaluate("window.__requests.filter(r=>r.cmd==='scan_tool').slice(-1)[0].args.request")
        assert request['fps_bitrate_mode']=='auto',request
        browser.close()
        print("PASS: files, track dialog, neutral preflight, FPS queue geometry and tooltips")
finally:
    server.terminate()
    server.wait(timeout=10)
