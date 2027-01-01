"""Regression for empty Audio Sync queues and shared panel spacing."""
from pathlib import Path
exec(Path(__file__).with_name('test-sync-batch.py').read_text(encoding='utf8').split('server=subprocess.Popen(["node"',1)[0])
init=init.replace("return {status:'constant',delay_ms:-994","return {method:'standard',cached:true,status:'constant',delay_ms:-994")
server=subprocess.Popen(["node",str(root/"node_modules/vite/bin/vite.js"),"preview","--host","127.0.0.1","--port","4199","--strictPort"],cwd=root,stdout=subprocess.DEVNULL,stderr=subprocess.DEVNULL)
try:
    for _ in range(80):
        try:
            urllib.request.urlopen("http://127.0.0.1:4199",timeout=1);break
        except Exception:time.sleep(.1)
    with sync_playwright() as p:
        browser=p.chromium.launch(executable_path=os.environ.get("CHROMIUM_PATH","/usr/bin/chromium"),headless=True,args=["--no-sandbox"])
        page=browser.new_page(viewport={"width":1450,"height":920})
        errors=[];page.on("pageerror",lambda e: errors.append(str(e)))
        page.add_init_script(init)
        page.goto("http://127.0.0.1:4199")
        def nav(name):page.locator(".sidebar").get_by_role("button",name=name,exact=True).click()
        def gap(a,b):
            a=a.bounding_box();b=b.bounding_box();return b["y"]-a["y"]-a["height"]
        def near(a,b):
            assert abs(a-b)<1.1,(a,b)
        nav("Audio Sync")
        page.locator("#sync-reference").fill("D:/simple.flac")
        page.locator("#sync-target").fill("E:/simple.flac")
        page.get_by_role("tab",name="Пакетное сравнение").click()
        page.get_by_role("tab",name="Проверка",exact=True).click()
        expect(page.locator(".batch-queue")).to_be_visible()
        expect(page.locator(".batch-queue")).to_contain_text("Нет заданий для проверки")
        expect(page.locator(".app-toast").filter(has_text="Очередь проверки сформирована")).to_have_count(0)
        head=page.locator(".batch-queue-head")
        method=head.locator(".sync-method-inline")
        row=page.locator(".batch-method-row")
        actions=row.locator(".batch-queue-actions")
        near(gap(method,actions),16)
        near(gap(actions,page.locator(".batch-table")),16)
        near(head.bounding_box()["x"]+head.bounding_box()["width"]-method.bounding_box()["x"]-method.bounding_box()["width"],16)
        near(method.bounding_box()["y"]-head.bounding_box()["y"],16)
        page.get_by_role("tab",name="Простое сравнение").click()
        page.locator(".sync-analyze").click()
        result=page.locator(".section-heading-stack").filter(has_text="Результат анализа")
        expect(result).to_contain_text("Стандартный анализ")
        expect(result).to_contain_text("Из кэша")
        near(gap(result.locator("h2"),result.locator(".section-heading-meta")),4)
        for name in ["Метаданные","Звуковые дорожки","Кодирование аудио","Кодирование видео"]:
            nav(name)
            stack=page.locator(".generic-queue .section-heading-stack")
            expect(stack).to_contain_text("0 файлов / 0 выбрано")
            near(gap(stack.locator("h2"),stack.locator(".muted")),4)
        for name,kind in [("Subtitle Sync","subtitle"),("Chapter Sync","chapter")]:
            nav(name)
            for tab in ["Простое исправление","Пакетное исправление"]:
                page.get_by_role("tab",name=tab).click()
                field=page.locator(".source .field")
                near(gap(field.locator("label"),field.locator(".source-row")),8)
                near(gap(field,page.locator(".subtitle-delay")),16)
                if tab=="Пакетное исправление":
                    delay=page.locator(".subtitle-delay .signed-input").bounding_box()
                    apply=page.get_by_role("button",name="Применить ко всем",exact=True).bounding_box()
                    near(delay["height"],apply["height"])
                    near(delay["y"]+delay["height"],apply["y"]+apply["height"])
        nav("Звуковые дорожки")
        page.get_by_role("button",name="Флаги default",exact=True).click()
        editor=page.locator(".flag-editor")
        near(gap(editor.locator(".tool-tabs"),editor.locator("textarea")),16)
        assert not errors,errors
        print("PASS: empty queue, headings, sync labels, panel and flag spacing")
        browser.close()
finally:
    server.terminate()
    server.wait()

