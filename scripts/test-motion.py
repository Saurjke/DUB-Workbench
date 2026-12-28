"""Real pointer-input navigation regression in Chromium (mock Tauri IPC).
Never use DOM .click() for stress sequences: it bypasses hit-testing.
"""
from pathlib import Path
exec((Path(__file__).with_name('test-ui.py')).read_text().split('server=subprocess.Popen',1)[0])
server=subprocess.Popen(["node",str(root/"node_modules/vite/bin/vite.js"),"preview","--host","127.0.0.1","--port","4176","--strictPort"],cwd=root,stdout=subprocess.DEVNULL,stderr=subprocess.DEVNULL)
try:
    for _ in range(80):
        try:
            with urllib.request.urlopen("http://127.0.0.1:4176",timeout=1):break
        except Exception:time.sleep(.1)
    with sync_playwright() as p:
        browser=p.chromium.launch(executable_path=os.getenv("CHROMIUM_PATH","/usr/bin/chromium"),headless=True,args=["--no-sandbox"])
        page=browser.new_page(viewport={"width":1920,"height":1080},reduced_motion="reduce")
        errors=[];page.on("pageerror",lambda error:errors.append(str(error)))
        page.add_init_script(init+"""
        window.pointerHits=[];
        document.addEventListener('click',e=>{
          if(e.isTrusted)window.pointerHits.push(e.target.closest('button')?.innerText.trim()||e.target.tagName);
        },true);
        window.nativeTransitions=0;
        if(document.startViewTransition){
          const start=document.startViewTransition.bind(document);
          document.startViewTransition=(...args)=>{window.nativeTransitions++;return start(...args)};
        }
        """)
        page.goto("http://127.0.0.1:4176")
        expect(page.locator(".home-section-title")).to_contain_text("5 / 5 найдены")
        expect(page.locator(".tool-health")).to_have_count(0)
        total=0
        def pointer(button, box=None):
            global total
            if box is None:box=button.bounding_box()
            assert box
            expected=button.inner_text().strip()
            count=page.evaluate("window.pointerHits.length")
            page.mouse.click(box["x"]+box["width"]/2,box["y"]+box["height"]/2)
            hits=page.evaluate("(n)=>window.pointerHits.slice(n)",count)
            assert hits==[expected],(expected,hits)
            total+=1
        def nav(name):return page.locator(".sidebar").get_by_role("button",name=name,exact=True)
        def nav_to(name):
            button=nav(name)
            button.scroll_into_view_if_needed()
            pointer(button)
            if name=="Главная":expect(button).to_have_attribute("aria-current","page")
            else: expect(button).to_have_class(re.compile(r"\bactive\b"))
        def burst(selector,indices,role=True,fixed=True):
            buttons=page.locator(selector)
            boxes=[b.bounding_box() for b in buttons.all()]
            for i in indices:
                button=page.locator(selector).nth(i)
                pointer(button,boxes[i] if fixed else None)
                if role:
                    assert button.get_attribute("aria-selected")=="true",(selector,i)
                else:
                    assert "primary" in button.get_attribute("class").split(),(selector,i)
        def geometry():
            return page.locator(".mux-fields > .source").first.evaluate("""e=>{
              const field=e.querySelector('.mux-source-field');
              const label=field.querySelector('label').getBoundingClientRect();
              const input=field.querySelector('input').getBoundingClientRect();
              const panel=e.getBoundingClientRect();
              const tabs=document.querySelector('.mux-tabs').getBoundingClientRect();
              return [panel.top-tabs.bottom,label.top-panel.top,input.top-label.bottom,input.height].map(n=>Math.round(n*10)/10);
            }""")
        # Cold navigation: hold the lazy chunk while user clicks another
        # page/tab, then release it. Late import must not overwrite the latest action.
        held=[]
        page.route("**/MuxPane-*.js",lambda route:held.append(route))
        pointer(nav("MKV Merge"))
        page.wait_for_timeout(70)
        assert held,"Expected cold MKV chunk"
        nav_to("Настройки")
        pointer(page.get_by_role("tab",name="Аудио",exact=True))
        for route in held:route.continue_()
        page.unroute("**/MuxPane-*.js")
        page.wait_for_timeout(200)
        assert page.get_by_role("tab",name="Аудио",exact=True).get_attribute("aria-selected")=="true"
        nav_to("MKV Merge")
        expect(page.locator("#mux-source-video")).to_be_visible()
        baseline=geometry()
        assert baseline==[16,17,8,42],baseline
        # Verify real intermediate visual frames, with no snapshot interception.
        pointer(page.locator(".mux-tabs button").nth(1))
        assert page.locator("#mux-source-audio").is_visible()
        assert page.locator(".mux-fields > .panel").first.evaluate("""e=>e.getAnimations().some(a=>a.effect.getTiming().duration===260)""")
        page.wait_for_timeout(80)
        opacity=page.locator(".mux-fields > .panel").first.evaluate("e=>Number(getComputedStyle(e).opacity)")
        assert .78<opacity<1,opacity
        assert geometry()==baseline
        # A dropdown can be opened immediately, while the panel is still fading.
        combo=page.get_by_role("combobox",name="Позиция")
        pointer(combo)
        expect(page.get_by_role("listbox")).to_be_visible()
        assert page.locator(".mux-fields > .panel").first.evaluate("e=>e.getAnimations().length")==0
        combo.press("Escape")
        # Physical mouse clicks at fixed tab coordinates, no waits for animation.
        for mode in ("on","off","system"):
            page.evaluate("(m)=>localStorage.setItem('dub-tab-motion',m)",mode)
            burst(".mux-tabs button",[2,3,4,5,0,1]*8)
        page.evaluate("localStorage.setItem('dub-tab-motion','on')")
        nav_to("Настройки")
        burst(".settings-tabs button",[1,2,0]*8)
        pointer(page.get_by_role("tab",name="Внешний вид"))
        page.get_by_role("button",name="Светлая").click()
        nav_to("MKV Merge")
        burst(".mux-tabs button",[0,1,2,3,4,5]*5)
        page.get_by_role("tab",name="Вложения",exact=True).click()
        page.get_by_label("Экспертные настройки",exact=True).click()
        page.get_by_role("dialog",name="Экспертные настройки вложений").get_by_role("button",name="Включить").click()
        burst(".attachment-tabs button",[1,0]*12)
        page.get_by_role("button",name="Настройки MKV Merge").click()
        dialog=page.get_by_role("dialog",name="Настройки MKV Merge")
        expect(dialog).to_be_visible()
        page.wait_for_timeout(200)
        burst(".mux-settings-tabs button",[1,2,3,0]*8)
        dialog.get_by_role("button",name="Закрыть настройки MKV Merge").click()
        nav_to("FPS аудио") # Load the tool module before warm-tab stress.
        for name,count in [("Пакетная задержка",3),("Другие операции",3),("Метаданные",4),("Звуковые дорожки",3)]:
            nav_to(name)
            selector=".content > .tool-tabs button"
            expect(page.locator(selector)).to_have_count(count)
            burst(selector,list(range(count))*8,role=False)
        # All sidebar destinations, both hot and cold, including home.
        names=["Главная","Пакетная задержка","Другие операции","FPS аудио","Метаданные","Переименование","Звуковые дорожки","Кодирование аудио","Кодирование видео","MKV Merge","Настройки"]
        for name in names*4:nav_to(name)
        page.set_viewport_size({"width":930,"height":850})
        page.evaluate("()=>new Promise(r=>requestAnimationFrame(()=>requestAnimationFrame(r)))")
        for name in names:nav_to(name)
        nav_to("MKV Merge")
        burst(".mux-tabs button",[0,1,2,3,4,5]*5)
        assert page.evaluate("document.documentElement.scrollWidth<=innerWidth")
        # Native snapshot API must never be invoked; animations settle.
        page.wait_for_timeout(350)
        assert page.evaluate("window.nativeTransitions")==0
        assert page.evaluate("document.getAnimations().filter(a=>a.effect.getTiming().duration===260).length")==0
        assert not errors,errors
        print(f"PASS: {total} trusted mouse clicks, each reached the actual button and selected the requested tab/page; all modes, light/dark, fixed coordinates, 930/1920 widths, animation intermediate frame, no document capture or lingering navigation effects")
        browser.close()
finally:
    server.terminate();server.wait(timeout=10)
