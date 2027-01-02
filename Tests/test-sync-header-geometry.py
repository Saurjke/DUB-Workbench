from pathlib import Path
exec(Path(__file__).with_name('test-sync-batch.py').read_text(encoding='utf8').split('server=subprocess.Popen(["node"',1)[0])
server=subprocess.Popen(["node",str(root/"node_modules/vite/bin/vite.js"),"preview","--host","127.0.0.1","--port","4199","--strictPort"],cwd=root,stdout=subprocess.DEVNULL,stderr=subprocess.DEVNULL)
try:
    for _ in range(80):
        try:urllib.request.urlopen("http://127.0.0.1:4199",timeout=1);break
        except Exception:time.sleep(.1)
    with sync_playwright() as p:
        browser=p.chromium.launch(executable_path=os.environ.get("CHROMIUM_PATH","/usr/bin/chromium"),headless=True,args=["--no-sandbox"])
        page=browser.new_page(viewport={"width":1450,"height":920})
        page.add_init_script(init)
        page.goto("http://127.0.0.1:4199")
        page.locator(".sidebar").get_by_role("button",name="Audio Sync",exact=True).click()
        def rect(selector):return page.locator(selector+":visible").bounding_box()
        def stack(selector):
            title=rect(selector+" h2");meta=page.locator(selector+" .muted:visible").first.bounding_box()
            assert abs(title["x"]-meta["x"])<1,(title,meta)
            assert abs(meta["y"]-title["y"]-title["height"]-4)<1,(title,meta)
            assert page.locator(selector+" .muted:visible").first.evaluate("e=>getComputedStyle(e).fontSize")=="12px"
        def control_sizes(selector):
            controls=page.locator(selector+":visible")
            assert controls.count()>0,selector
            for b in controls.all():
                box=b.bounding_box()
                assert abs(box["height"]-42)<1,(selector,b.inner_text(),box)
                if "icon-button" in (b.get_attribute("class") or ""):
                    assert abs(box["width"]-42)<1,(selector,box)
        def clear_icon(selector):
            return page.locator(selector+":visible > button:last-child > svg").evaluate_all(
                "els=>els.map(e=>{const r=e.getBoundingClientRect();return [r.width,r.height,e.getAttribute('stroke-width'),Array.from(e.children).map(c=>[c.tagName,c.getAttribute('d'),c.getAttribute('x1'),c.getAttribute('y1'),c.getAttribute('x2'),c.getAttribute('y2')])]})")
        for width in [1920,1450,1240,1150,1050,930]:
            page.set_viewport_size({"width":width,"height":920})
            positions=[]
            for mode in ["Простое сравнение","Пакетное сравнение","Простое сравнение","Пакетное сравнение"]:
                page.get_by_role("tab",name=mode).click()
                prefix="#sync-" if mode.startswith("Простое") else "#batch-sync-"
                positions.append([rect(prefix+"reference"),rect(prefix+"target"),rect(".sync-navigation")])
                assert page.evaluate("document.documentElement.scrollWidth<=innerWidth")
                if prefix=="#sync-":
                    control_sizes(".sync-input .source-row > button")
                    control_sizes(".sync-actions > button")
                    clear=clear_icon(".sync-input .source-row")
                    assert len(clear)==2 and all(x[:2]==[18,18] for x in clear),clear
                else:
                    control_sizes(".batch-source .source-row > button")
                    control_sizes(".batch-actions > button")
                    control_sizes(".batch-match .section-head > button")
                    assert clear_icon(".batch-source .source-row")==clear
            for pos in positions[1:]:
                for a,b in zip(positions[0],pos):
                    for key in ["x","y","height"]:
                        assert abs(a[key]-b[key])<1,(width,key,a,b)
            stack(".batch-match .section-heading-stack")
            page.get_by_role("tab",name="Проверка",exact=True).click()
            stack(".batch-queue-summary")
            control_sizes(".batch-method-row > button")
            control_sizes(".batch-queue-actions > button")
            page.get_by_role("tab",name="Сопоставление",exact=True).click()
        page.set_viewport_size({"width":1450,"height":920})
        for name in ["Subtitle Sync","Chapter Sync"]:
            page.locator(".sidebar").get_by_role("button",name=name,exact=True).click()
            for tab in ["Простое исправление","Пакетное исправление"]:
                page.get_by_role("tab",name=tab).click()
                stack(".subtitle-queue .section-heading-stack")
        page.locator(".sidebar").get_by_role("button",name="MKV Merge",exact=True).click()
        expect(page.locator(".mux-table .section-heading-stack .muted:visible")).to_have_text("0 из 0")
        for tab in ["Видео","Аудио","Субтитры","Главы","Вложения","Объединение"]:
            page.get_by_role("tab",name=tab,exact=True).click()
            stack(".section-heading-stack:visible")
        print("PASS: fixed input positions across six window sizes; all requested headings stacked",flush=True)
        browser.close()
finally:
    server.terminate();server.wait()
