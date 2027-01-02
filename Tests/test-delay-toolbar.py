"""Regression: duplicate batch start actions and compact clear toolbar."""
from pathlib import Path
exec(Path(__file__).with_name("test-ui.py").read_text(encoding="utf-8").split("server=subprocess.Popen",1)[0])
init=init.replace("if(cmd==='run_tasks')return null;", """if(cmd==='run_tasks'){
 await new Promise(r=>setTimeout(r,1500));
 await window.__emit('dub-log',{message:'[eac3to] Creating file E:/\u0410\u043d\u0438\u043c\u0435/result.ac3',error:false});
 for(const [i,input] of args.selected.entries())await window.__emit('dub-job',{input,status:'done',message:'OK',done:i+1,total:args.selected.length});
 return null;
}""")
# Simulate a file added to a delay subfolder while the application is open.
init=init.replace("tasks:['a.mp3','b.mp3'].map", "tasks:(window.__extraDelayFiles?['a.mp3','b.mp3','episode-new.mp3']:['a.mp3','b.mp3']).map")
server=subprocess.Popen(["node",str(root/"node_modules/vite/bin/vite.js"),"preview","--host","127.0.0.1","--port","4183","--strictPort"],cwd=root,stdout=subprocess.DEVNULL,stderr=subprocess.DEVNULL)
try:
    for _ in range(80):
        try:
            urllib.request.urlopen("http://127.0.0.1:4183",timeout=1);break
        except Exception:time.sleep(.1)
    with sync_playwright() as p:
        browser=p.chromium.launch(executable_path=os.getenv("CHROMIUM_PATH","/usr/bin/chromium"),headless=True,args=["--no-sandbox"])
        page=browser.new_page(viewport={"width":1450,"height":920})
        page.add_init_script(init)
        page.add_init_script("localStorage.setItem('dub-expert-mode','true')")
        page.goto("http://127.0.0.1:4183")
        page.locator(".sidebar").get_by_role("button",name="Пакетная задержка",exact=True).click()
        head=page.locator(".delay-queue-head")
        start=head.get_by_role("button",name="Запустить обработку")
        footer=page.locator(".delay-queue .queue-footer").get_by_role("button",name="Запустить обработку")
        clear=head.get_by_role("button",name="Очистить",exact=True)
        rescan=page.get_by_role("button",name="Перепроверить папку",exact=True)
        expect(rescan).to_be_disabled()
        expect(rescan).to_have_text("")
        expect(rescan).to_have_attribute("data-tooltip","Перепроверить папку")
        expect(start).to_be_disabled()
        expect(footer).to_be_disabled()
        expect(clear).to_have_text("")
        expect(clear).to_have_attribute("data-tooltip","Очистить")
        page.locator("#root").fill("D:/Audio")
        expect(start).to_be_enabled()
        expect(footer).to_be_enabled()
        expect(rescan).to_be_enabled()
        source=page.locator("#root").bounding_box()
        button=rescan.bounding_box()
        assert abs(source["height"]+2-button["height"])<1 or abs(source["height"]-button["height"])<1,(source,button)
        assert abs(button["width"]-button["height"])<1,button
        scans=page.evaluate("window.__requests.filter(r=>r.cmd==='scan_folders').length")
        page.evaluate("window.__extraDelayFiles=true")
        rescan.click()
        expect(rescan).to_be_disabled()
        expect(page.locator(".delay-queue tbody tr")).to_have_count(3)
        expect(page.locator(".delay-queue tbody")).to_contain_text("episode-new.mp3")
        expect(page.locator("#root")).to_have_value("D:/Audio")
        assert page.evaluate("window.__requests.filter(r=>r.cmd==='scan_folders').length")==scans+1
        page.evaluate("window.__extraDelayFiles=false")
        rescan.click()
        expect(page.locator(".delay-queue tbody tr")).to_have_count(2)
        expect(start).to_be_enabled()
        for width in [1920,1450,1100,950]:
            page.set_viewport_size({"width":width,"height":920})
            boxes=[x.bounding_box() for x in [head.locator(".search"),clear,start]]
            assert abs(boxes[0]["height"]-boxes[1]["height"])<1
            assert abs(boxes[1]["height"]-boxes[1]["width"])<1
            assert abs(boxes[0]["height"]-boxes[2]["height"])<1
            assert page.evaluate("document.documentElement.scrollWidth<=innerWidth")
            row=page.locator(".delay-queue tbody tr").first
            cells=row.locator("td").evaluate_all("els=>els.map(e=>{const r=e.getBoundingClientRect();return {x:r.x,w:r.width}})")
            assert abs(cells[0]["w"]-cells[-1]["w"])<1,cells
            assert cells[1]["w"]>0 and cells[2]["x"]>=cells[1]["x"]+cells[1]["w"]-1,cells
            if width>=1450:assert cells[1]["w"]>sum(c["w"] for c in cells[2:5]),cells
            expect(row.locator(".filename small")).to_have_count(0)
        page.set_viewport_size({"width":1450,"height":920})
        boxes=[x.bounding_box() for x in [head.locator(".search"),clear,start]]
        assert boxes[0]["x"]<boxes[1]["x"]<boxes[2]["x"]
        name=page.locator(".delay-queue tbody .filename").first
        name.scroll_into_view_if_needed()
        page.wait_for_timeout(250)
        page.mouse.move(10,10)
        name.hover()
        tip=page.locator("#dub-tooltip")
        expect(tip.locator("strong")).to_have_text(["Исходный","Результат"])
        expect(tip).to_contain_text("a.mp3")
        expect(start.locator(".lucide-chevron-right-icon")).to_have_count(1)
        expect(footer.locator(".lucide-chevron-right-icon")).to_have_count(1)
        log=page.locator('.panel.log')
        toggle=log.locator('.log-toggle')
        expect(toggle).to_have_attribute('aria-expanded','true')
        expect(log.locator('.log-lines')).to_be_visible()
        toggle.click()
        expect(toggle).to_have_attribute('aria-expanded','false')
        expect(log.locator('.log-lines')).to_be_hidden()
        expect(log.locator('progress')).to_be_hidden()
        expect(log.locator('.section-head .muted')).to_be_visible()
        start.click()
        expect(head.get_by_role("button",name="Остановить")).to_be_visible()
        expect(rescan).to_be_disabled()
        buttons=[head.locator(".queue-stop"),head.locator(".queue-run"),page.locator(".delay-queue .queue-footer .queue-stop"),page.locator(".delay-queue .queue-footer .queue-run")]
        sizes=[b.bounding_box() for b in buttons]
        assert all(abs(s["height"]-sizes[0]["height"])<1 for s in sizes),sizes
        assert abs(sizes[0]["width"]-sizes[2]["width"])<1 and abs(sizes[1]["width"]-sizes[3]["width"])<1,sizes
        assert abs(sizes[2]["y"]-sizes[3]["y"])<1,sizes
        assert abs(sizes[0]["x"]-sizes[2]["x"])<1 and abs(sizes[1]["x"]-sizes[3]["x"])<1,sizes
        expect(page.locator(".delay-queue tbody .status.done")).to_have_count(2)
        assert page.evaluate("window.__requests.filter(r=>r.cmd==='run_tasks').length")==1
        expect(log.locator('.log-lines')).to_be_hidden()
        expect(log.locator('.section-head .muted')).to_contain_text('2 / 2')
        toggle.click()
        expect(log.locator('.log-lines')).to_be_visible()
        expect(log.locator('.log-lines')).to_contain_text('E:/Аниме/result.ac3')
        clear.click()
        expect(start).to_be_disabled()
        page.locator("#root").fill("D:/Audio2")
        expect(footer).to_be_enabled()
        footer.click()
        expect(page.locator(".delay-queue tbody .status.done")).to_have_count(2)
        assert page.evaluate("window.__requests.filter(r=>r.cmd==='run_tasks').length")==2
        # All execution-log implementations expose the same toggle.
        for section in ['Кодирование аудио','MKV Merge']:
            page.locator('.sidebar').get_by_role('button',name=section,exact=True).click()
            if section=='MKV Merge':
                page.get_by_role('tab',name='Объединение',exact=True).click()
            panel=page.locator('.panel.log:visible')
            switch=panel.locator('.log-toggle')
            expect(switch).to_have_attribute('aria-expanded','true')
            switch.click()
            expect(panel.locator('.log-lines')).to_be_hidden()
            switch.click()
            expect(panel.locator('.log-lines')).to_be_visible()
        browser.close()
        print("PASS: header/footer start, clear tooltip, matched dimensions, narrow layout, all log toggles and live Cyrillic log")
finally:
    server.terminate();server.wait(timeout=10)
