"""Regression: contextual checkbox tooltips in both languages and disabled controls."""
from pathlib import Path
exec(Path(__file__).with_name("test-ui.py").read_text(encoding="utf-8").split("server=subprocess.Popen",1)[0])
server=subprocess.Popen(["node",str(root/"node_modules/vite/bin/vite.js"),"preview","--host","127.0.0.1","--port","4186","--strictPort"],cwd=root,stdout=subprocess.DEVNULL,stderr=subprocess.DEVNULL)
try:
    for _ in range(80):
        try:urllib.request.urlopen("http://127.0.0.1:4186",timeout=1);break
        except Exception:time.sleep(.1)
    with sync_playwright() as p:
        browser=p.chromium.launch(executable_path=os.environ.get("CHROMIUM_PATH","/usr/bin/chromium"),headless=True,args=["--no-sandbox","--disable-background-networking"])
        page=browser.new_page(viewport={"width":1450,"height":920},reduced_motion="reduce")
        page.add_init_script(init)
        page.goto("http://127.0.0.1:4186")
        page.locator(".sidebar").get_by_role("button",name="MKV Merge",exact=True).click()
        page.get_by_role("tab",name="Объединение",exact=True).click()
        label=page.locator("label.option").filter(has_text="Требовать аудио в результате")
        label.hover(position={"x":35,"y":8})
        tip=page.locator("#dub-tooltip")
        expect(tip).to_contain_text("Не позволяет создать MKV без аудиодорожек")
        expect(tip).to_be_visible()
        first=tip.bounding_box()
        label_rect=label.bounding_box()
        assert abs(first["y"]+first["height"]-(label_rect["y"]+8-12))<2
        page.mouse.move(label_rect["x"]+100,label_rect["y"]+10)
        page.wait_for_timeout(80)
        second=tip.bounding_box()
        assert abs(second["x"]-first["x"]-65)<2
        assert abs(second["y"]-first["y"]-2)<2
        page.mouse.move(10,10)
        expect(tip).to_be_hidden()
        label.click(position={"x":35,"y":8})
        expect(label.locator("input")).not_to_be_checked()
        crc=page.get_by_role("checkbox",name="Добавить CRC32",exact=True)
        crc.check()
        old_crc=page.locator("label.option").filter(has_text="Удалить старый CRC")
        expect(old_crc.locator("input")).to_be_disabled()
        old_crc.hover(position={"x":35,"y":8})
        expect(tip).to_contain_text("Удаляет старую контрольную сумму")
        expect(tip).to_be_visible()
        page.evaluate("localStorage.setItem('dub-language','en')")
        page.reload()
        page.locator(".sidebar").get_by_role("button",name="MKV Merge",exact=True).click()
        page.get_by_role("tab",name="Merge",exact=True).click()
        label=page.locator("label.option").filter(has_text="Require audio")
        label.hover(position={"x":35,"y":8})
        expect(tip).to_contain_text("Prevents creating an MKV without audio tracks")
        expect(tip).to_be_visible()
        # Edge placement and native title conversion use the same global mechanism.
        page.evaluate("""() => {const a=document.createElement('span');a.id='edge-tip';a.title='Edge tooltip';a.textContent='edge';Object.assign(a.style,{position:'fixed',top:'1px',right:'1px',zIndex:'9000'});document.body.append(a)}""")
        edge=page.locator("#edge-tip")
        edge.hover()
        expect(tip).to_have_text("Edge tooltip")
        box=tip.bounding_box()
        assert box["x"]>=8 and box["y"]>=8 and box["x"]+box["width"]<=1450-8+1
        assert box["y"]>=edge.bounding_box()["y"]+edge.bounding_box()["height"]/2
        page.mouse.move(50,50)
        expect(tip).to_be_hidden()
        page.evaluate("""() => {const d=document.createElement('dialog');d.innerHTML='<button data-tooltip="Dialog tooltip">Hover</button>';document.body.append(d);d.showModal()}""")
        page.get_by_role("button",name="Hover",exact=True).hover()
        expect(tip).to_have_text("Dialog tooltip")
        expect(tip).to_be_visible()
        assert tip.evaluate("e=>e.matches(':popover-open')")
        browser.close()
        print("PASS: checkbox text hover, toggling, disabled checkbox help and RU/EN tooltips")
finally:
    server.terminate();server.wait(timeout=10)
