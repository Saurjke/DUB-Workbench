"""Chromium renderer live JS heap / DOM / IPC smoke audit with mocked Tauri.
Run after npm run build. This is not a Windows WebView2 process RSS measurement.
"""
from pathlib import Path
import json
exec((Path(__file__).with_name('test-ui.py')).read_text().split('server=subprocess.Popen',1)[0])
server=subprocess.Popen(["node",str(root/"node_modules/vite/bin/vite.js"),"preview","--host","127.0.0.1","--port","4174","--strictPort"],cwd=root,stdout=subprocess.DEVNULL,stderr=subprocess.DEVNULL)
try:
    for _ in range(80):
        try:
            with urllib.request.urlopen("http://127.0.0.1:4174",timeout=1):break
        except Exception:time.sleep(.1)
    with sync_playwright() as p:
        browser=p.chromium.launch(executable_path=os.getenv("CHROMIUM_PATH","/usr/bin/chromium"),headless=True,args=["--no-sandbox"])
        page=browser.new_page(viewport={"width":1920,"height":1080})
        page.add_init_script(init)
        page.goto("http://127.0.0.1:4174")
        expect(page.locator(".home-section-title")).to_contain_text("5 / 5 найдены")
        expect(page.locator(".tool-health")).to_have_count(0)
        cdp=page.context.new_cdp_session(page)
        def chromium_pss():
            # Linux proportional resident memory across the isolated Chromium tree.
            # PSS apportions shared mappings; this excludes the Vite and Python test processes.
            total=0;count=0
            for proc in Path('/proc').glob('[0-9]*'):
                try:
                    exe=Path(os.readlink(proc/'exe')).name
                    if exe not in ('chromium','chrome','chrome-headless-shell'):continue
                    m=re.search(r'^Pss:\s+(\d+) kB',(proc/'smaps_rollup').read_text(),re.MULTILINE)
                    if m:total+=int(m.group(1));count+=1
                except (OSError,PermissionError):pass
            return {'chromium_PSS_MiB':round(total/1024,1),'chromium_processes':count} if count else {}
        def sample():
            page.evaluate("window.__calls.length=0; window.__requests.length=0")
            page.wait_for_timeout(250)
            cdp.send("HeapProfiler.collectGarbage")
            heap=cdp.send("Runtime.getHeapUsage")
            dom=cdp.send("Memory.getDOMCounters")
            return {"heap_MiB":round(heap["usedSize"]/1048576,3), **dom,**chromium_pss()}
        def nav(name):
            page.locator(".sidebar").get_by_role("button",name=name,exact=True).click()
            page.wait_for_timeout(400)
            page.wait_for_function("!document.getAnimations().some(a=>a.effect.getTiming().duration===260)")
        names=page.locator(".sidebar .nav:not(.github-link)").all_inner_texts()
        def cycle():
            for name in names:
                nav(name)
                if name in ["Пакетная задержка","Другие операции","Метаданные","Звуковые дорожки","MKV Merge","Настройки"]:
                    selector=".mux-tabs" if name=="MKV Merge" else ".settings-tabs" if name=="Настройки" else ".tool-tabs"
                    expect(page.locator(selector).first).to_be_visible()
                    tabs=page.locator(selector).first.locator("button")
                    for i in range(tabs.count()):
                        tabs.nth(i).click()
                        page.wait_for_timeout(360)
                        page.wait_for_function("!document.getAnimations().some(a=>a.effect.getTiming().duration===260)")
            nav("Главная")
        result={"startup":sample()}
        cycle()
        result["warm"]=sample()
        for n in range(int(os.getenv("MEMORY_CYCLES","5"))):
            cycle()
            result["cycle_"+str(n+1)]=sample()
        print(json.dumps(result,ensure_ascii=False,indent=2))
        browser.close()
finally:
    server.terminate();server.wait(timeout=10)
