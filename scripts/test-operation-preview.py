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
        browser.close()
        print("PASS: files, track dialog and neutral preflight for flags and track order")
finally:
    server.terminate()
    server.wait(timeout=10)
