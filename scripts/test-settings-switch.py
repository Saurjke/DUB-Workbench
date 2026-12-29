"""Regression: real switch geometry, keyboard, themes, and saved settings."""
from pathlib import Path
exec(Path(__file__).with_name('test-ui.py').read_text(encoding='utf-8').split('server=subprocess.Popen',1)[0])
server=subprocess.Popen(["node",str(root/"node_modules/vite/bin/vite.js"),"preview","--host","127.0.0.1","--port","4180","--strictPort"],cwd=root,stdout=subprocess.DEVNULL,stderr=subprocess.DEVNULL)
try:
    for _ in range(80):
        try:
            urllib.request.urlopen("http://127.0.0.1:4180",timeout=1);break
        except Exception:time.sleep(.1)
    with sync_playwright() as p:
        browser=p.chromium.launch(executable_path=os.environ.get("CHROMIUM_PATH","/usr/bin/chromium"),headless=True,args=["--no-sandbox","--disable-background-networking","--disable-component-update","--disable-sync","--disable-breakpad","--disable-crash-reporter","--proxy-server=http://127.0.0.1:9","--proxy-bypass-list=127.0.0.1;localhost"])
        page=browser.new_page(viewport={"width":1450,"height":920},reduced_motion="reduce")
        errors=[];page.on("pageerror",lambda e:errors.append(str(e)))
        page.add_init_script(init)
        page.goto("http://127.0.0.1:4180")
        page.locator(".sidebar").get_by_role("button",name="GitHub",exact=True).click()
        assert page.evaluate("window.__requests.some(r=>r.cmd==='open_project_repository')")
        page.locator(".sidebar").get_by_role("button",name="Настройки",exact=True).click()
        def tab(name):page.get_by_role("tab",name=name,exact=True).click()
        def bounds(sw):
            result=sw.evaluate("""e=>{const t=e.querySelector('.switch-track'),k=e.querySelector('.switch-thumb'),a=t.getBoundingClientRect(),b=k.getBoundingClientRect(),r=e.getBoundingClientRect();return {w:a.width,h:a.height,kw:b.width,kh:b.height,left:b.left-a.left,right:a.right-b.right,top:b.top-a.top,bottom:a.bottom-b.bottom,track:getComputedStyle(t).backgroundColor,thumb:getComputedStyle(k).backgroundColor,rowRight:r.right-a.right}}""")
            assert abs(result["w"]-44)<.1 and abs(result["h"]-24)<.1,result
            assert abs(result["kw"]-18)<.1 and abs(result["kh"]-18)<.1,result
            assert result["left"]>=2.9 and result["right"]>=2.9 and abs(result["top"]-3)<.1 and abs(result["bottom"]-3)<.1,result
            assert abs(result["rowRight"])<1,result
            return result
        def verify(sw):
            sw.scroll_into_view_if_needed()
            original=sw.get_attribute("aria-checked")
            first=bounds(sw)
            sw.locator(".switch-track").click()
            assert sw.evaluate("e=>getComputedStyle(e).outlineStyle==='none' && getComputedStyle(e.querySelector('.switch-track')).outlineStyle==='none'")
            row=sw.locator("..")
            expect(row.locator(".switch-description")).to_be_visible()
            assert row.evaluate("e=>{const a=e.querySelector('.switch-label').getBoundingClientRect(),b=e.querySelector('.switch-description').getBoundingClientRect(),c=e.querySelector('button').getBoundingClientRect(),r=e.getBoundingClientRect();return b.top>a.bottom && Math.abs(c.top+c.height/2-r.top-r.height/2)<1 && getComputedStyle(e).userSelect==='none'}")
            expect(sw).to_have_attribute("aria-checked","false" if original=="true" else "true")
            second=bounds(sw)
            assert abs(second["left"]-first["left"])==20,(first,second)
            assert first["track"]!=second["track"],(first,second)
            sw.focus()
            sw.press("Space")
            assert sw.evaluate("e=>getComputedStyle(e.querySelector('.switch-track')).outlineStyle==='solid'")
            expect(sw).to_have_attribute("aria-checked",original)
            bounds(sw)
            sw.locator(".switch-track").click()
            expect(sw).to_have_attribute("aria-checked","false" if original=="true" else "true")
            sw.press("Enter")
            expect(sw).to_have_attribute("aria-checked",original)
        for theme in ["Тёмная","Светлая"]:
            tab("Внешний вид")
            page.get_by_role("button",name=theme,exact=True).click()
            for width in [930,1450,1920]:
                page.set_viewport_size({"width":width,"height":920})
                tab("Общее")
                verify(page.get_by_role("switch",name="Показывать журналы выполнения во всех инструментах"))
                tab("Аудио")
                switches=page.get_by_role("switch")
                expect(switches).to_have_count(5)
                for sw in switches.all():verify(sw)
                if width==1450 and os.getenv("SWITCH_SCREENSHOTS"):
                    page.screenshot(path=str(root.parent/("switch-"+("dark" if theme=="Тёмная" else "light")+".png")),full_page=True)
        tab("Общее")
        expert=page.get_by_role("switch",name="Показывать журналы выполнения во всех инструментах")
        expert.click()
        assert page.evaluate("localStorage.getItem('dub-expert-mode')") == expert.get_attribute("aria-checked")
        tab("Аудио")
        dial=page.get_by_role("switch",name="Сохранить DialNorm для AC3 / E-AC3 / TrueHD")
        normalize=page.get_by_role("switch",name="Нормализация пиков")
        dial.click();normalize.click()
        target=page.get_by_role("combobox",name="Целевой пиковый уровень")
        expect(target).to_be_visible()
        target.click()
        page.get_by_role("option",name="-2 dBTP · истинный пик (4.05+)",exact=True).click()
        for label in ["Измерять громкость (LUFS / True Peak)","Применять динамическую компрессию Dolby (DRC)","Применять DialNorm при декодировании"]:
            page.get_by_role("switch",name=label).click()
        expect(page.get_by_text("Выбранные параметры требуют eac3to 4.05",exact=False)).to_be_visible()
        page.get_by_role("button",name="Сохранить настройки",exact=True).click()
        saved=page.evaluate("window.__requests.filter(r=>r.cmd==='save_settings').at(-1).args.settings")
        assert saved["keep_dialnorm"] == (dial.get_attribute("aria-checked")=="true")
        assert saved["eac3to_normalize"] == (normalize.get_attribute("aria-checked")=="true")
        assert saved["eac3to_true_peak"]==-2
        assert saved["eac3to_loudness"] is True
        assert saved["eac3to_allow_drc"] is True
        assert saved["eac3to_apply_dialnorm"] is True
        assert not errors,errors
        print("PASS: audio and expert switches — 44x24 track, 18px thumb, 20px travel, both themes, three widths, keyboard and settings save")
        browser.close()
finally:
    server.terminate();server.wait(timeout=10)
