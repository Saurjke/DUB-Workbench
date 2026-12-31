import re
"""Smoke-test the production UI in Chromium using mocked Tauri IPC (not native tests).
Requires Python playwright and Chromium; run after npm run build.
"""
from pathlib import Path
import os, re, subprocess, time, urllib.request
from playwright.sync_api import sync_playwright, expect

root=Path(__file__).resolve().parents[1]
mocks=(root/"node_modules/@tauri-apps/api/mocks.js").read_text()
mocks=re.sub(r"^export .*?;\s*$","",mocks,flags=re.MULTILINE)
init=mocks+r"""
localStorage.setItem('dub-setup-state','complete');
window.__checkMode = 'ok';
window.__calls = [];
window.__requests = [];
window.__nextDialog = null;
window.__emit = (event,payload) => window.__TAURI_INTERNALS__.invoke('plugin:event|emit',{event,payload});
const settings={tools:{eac3to:'C:\\Media Tools\\eac3to\\eac3to.exe',ffmpeg:'C:\\Media Tools\\ffmpeg\\bin\\ffmpeg.exe',qaac:'C:\\Media Tools\\Qaac\\qaac64.exe',mkvmerge:'C:\\Media Tools\\mkvtoolnix\\mkvmerge.exe',mkvpropedit:'C:\\Media Tools\\mkvtoolnix\\mkvpropedit.exe'},qaac_quality:91,keep_dialnorm:true};
mockIPC(async (cmd,args) => {
 window.__calls.push(cmd);
 window.__requests.push({cmd,args});
 if(cmd==='load_settings')return settings;
 if(cmd==='check_tools'){
   await new Promise(r=>setTimeout(r,80));
   if(window.__checkMode==='error')throw new Error('Test IPC error');
   return ['eac3to','ffmpeg','qaac','mkvmerge','mkvpropedit'].map(k=>!args.settings.tools[k].includes('missing'));
 }
 if(cmd==='read_delay_file')return '+120\n-157';
 if(cmd==='audio_preview'){if(!args.request.audio_args.trim()||args.request.audio_args.includes('-o '))throw new Error('Недопустимый параметр');return args.request.audio_args;}
 if(cmd==='encode_preview')return '-hide_banner -nostdin -n '+(args.request.gpu_decode==='none'?'':'-hwaccel '+args.request.gpu_decode+' ')+'-i <источник> -c:v '+(args.request.preset==='custom'?args.request.custom_codec:args.request.preset.startsWith('hevc')?'hevc_nvenc':'h264_nvenc')+' '+(args.request.preset==='custom'?args.request.custom_args:'-cq '+args.request.cq)+' <результат>.'+args.request.format;
 if(cmd==='test_encode'){await new Promise(r=>setTimeout(r,200));if(args.request.gpu_decode==='cuda')throw new Error('FFmpeg: Cannot load CUDA driver');return 'Проверка на тестовом видео прошла';}
 if(cmd==='tool_versions')return ['3.34','7.1','2.87','92.0','92.0'];
 if(cmd==='open_tool_update'||cmd==='open_project_repository')return null;
 if(cmd==='save_settings'||cmd==='open_tool_guide'||cmd==='save_reference'||cmd==='save_original_bat'||cmd==='mux_pause')return null;
 if(cmd==='plugin:dialog|save')return window.__nextDialog;
 if(cmd==='mux_list') {
   const path=args.path;
   if(path==='D:/many')return Array.from({length:13},(_,i)=>path+'/'+String(i+1).padStart(2,'0')+'.mkv');
   if(path.match(/\.[a-z0-9]+$/i))return [path];
   const ext={video:'mkv',audio:'flac',subtitles:'ass',chapters:'xml',attachment:'ttf'}[args.kind];
   return [path+'/01.'+ext,path+'/02.'+ext];
 }
 if(cmd==='mux_inspect')return {tracks:[{id:0,type:'video',codec:'AVC',name:'',language:'jpn',default:true,forced:false,commentary:false},{id:1,type:'audio',codec:'AAC',name:args.path.includes('02')?'Studio, A':'Original',language:'jpn',default:true,forced:false,commentary:false},{id:4,type:'subtitles',codec:'ASS',name:'Субтитры RU',language:'rus',default:false,forced:false,commentary:false}],attachments:[],details:{container:{recognized:true}}};
 if(cmd==='mux_plan')return args.request.videos.map(v=>({input:v.path,output:args.request.destination+'/'+v.path.split('/').pop(),args:['-o',args.request.destination+'/'+v.path.split('/').pop(),v.path],warning:null,input_size:10485760,audio_count:2}));
 if(cmd==='mux_run'){for(const [i,input] of args.selected.entries()){await window.__emit('mux-job',{input,status:'running',message:'Processing',done:i,total:args.selected.length});await window.__emit('mux-progress',{input,percent:37});await new Promise(r=>setTimeout(r,1600));await window.__emit('mux-log',{message:'mkvmerge OK',error:false});await window.__emit('mux-job',{input,status:'done',message:'OK',done:i+1,total:args.selected.length,output_size:12582912});}return null;}

 if(cmd==='dialog_start_directory')return args.candidates.find(x=>x&&!x.includes('missing'))||'C:/Users/Test/';
 if(cmd==='plugin:dialog|open')return window.__nextDialog;
 if(cmd==='scan_folders'){
   const root=args.root;
   if(root.includes('slow'))await new Promise(r=>setTimeout(r,650));
   if(root.endsWith('.mp3'))throw new Error('Выберите папку');
   return {root,tasks:['a.mp3','b.mp3'].map((name,i)=>({name,input:root+'\\'+(i?'-100':'+100')+'\\'+name,output:root+'\\'+name,folder:i?'-100':'+100',delay:i?-100:100,engine:'ffmpeg',warning:null})),warnings:[]};
 }
 if(cmd==='scan_tool'){
   const r=args.request, root=r.root;
   if(root.includes('slow'))await new Promise(resolve=>setTimeout(resolve,650));
   if(root.includes('bad'))throw new Error('Некорректный источник');
   const paths=root.match(/\.[a-z0-9]+$/i)?[root]:[root+'\\a.mp3',root+'\\b.mp3'];
   const issue=r.kind==='tracks'&&![r.order,r.text,r.defaults,r.languages,r.dimensions].some(v=>v.trim())?'Укажите хотя бы один параметр дорожек или порядок ID':r.kind==='tags'&&!r.text.trim()?'Введите настройки кодирования':r.kind==='import'&&!r.audio_folder.trim()?'Выберите папку аудио и расширение':null;
   return {rows:paths.map(input=>({input,output:input+'-'+r.kind+'-'+r.delay,name:input.split('\\').pop(),engine:'mock',warning:null})),issue};
 }
 if(cmd==='inspect_tracks')return [{id:0,kind:'video',codec:'AVC',language:'jpn',name:'',default:true},{id:1,kind:'audio',codec:'AAC',language:'rus',name:'Studio',default:true}];
 if(cmd==='run_tool'){
   await new Promise(r=>setTimeout(r,200));
   for(const [i,input] of args.selected.entries())await window.__emit('tool-job',{input,status:'done',message:'OK',done:i+1,total:args.selected.length});
   return null;
 }
 if(cmd==='run_tasks')return null;
 throw new Error('Unexpected mock command: '+cmd);
},{shouldMockEvents:true});
"""
server=subprocess.Popen(["node",str(root/"node_modules/vite/bin/vite.js"),"preview","--host","127.0.0.1","--port","4173","--strictPort"],cwd=root,stdout=subprocess.DEVNULL,stderr=subprocess.DEVNULL)
try:
    for _ in range(80):
        try:
            with urllib.request.urlopen("http://127.0.0.1:4173",timeout=1):break
        except Exception:time.sleep(.1)
    with sync_playwright() as p:
        browser=p.chromium.launch(executable_path=os.getenv("CHROMIUM_PATH","/usr/bin/chromium"),headless=True,args=["--no-sandbox","--disable-background-networking","--disable-component-update","--disable-sync","--disable-breakpad","--disable-crash-reporter","--proxy-server=http://127.0.0.1:9","--proxy-bypass-list=127.0.0.1;localhost"])
        page=browser.new_page(viewport={"width":1920,"height":1080})
        errors=[];page.on("pageerror",lambda error: errors.append(str(error)))
        page.add_init_script(init+"\nlocalStorage.setItem('dub-tab-motion','off');")
        page.goto("http://127.0.0.1:4173")
        expect(page.locator(".home-section-title")).to_contain_text("5 / 5 найдены")
        expect(page.locator(".tool-health")).to_have_count(0)
        expect(page.locator("h1")).to_have_text("Главная")
        expect(page.locator(".shortcut")).to_have_count(10)
        expect(page.locator(".utility")).to_have_count(5)
        page.get_by_role("button",name="Форум разработчика").click()
        assert page.evaluate("window.__requests.at(-1).args.tool")=="eac3to"
        for shortcut in page.locator(".shortcut").all():
            name=shortcut.get_attribute("aria-label")
            shortcut.click()
            expect(page.locator(".operation-help")).to_be_visible()
            page.get_by_role("button",name="Главная",exact=True).click()
        page.screenshot(path=str(root.parent/"home-v0.3.0.png"),full_page=True)
        page.get_by_role("button",name="Открыть: Пакетная задержка").click()
        assert page.locator(".sidebar .chevron").count()==0
        expect(page.locator("#root")).to_have_attribute("placeholder",r"D:\Audio\Release")
        expect(page.locator(".operation-help")).to_contain_text("Разложите файлы")
        names=page.locator(".sidebar .nav:not(.github-link):not(.sidebar-version)").all_inner_texts()
        assert names==["Пакетная задержка","Другие операции","FPS аудио","Метаданные","Звуковые дорожки","Кодирование аудио","Кодирование видео","MKV Merge","Audio Sync","Настройки"],names
        for name in names[1:-1]:
            page.locator(".sidebar").get_by_role("button",name=name,exact=True).click()
            expect(page.locator(".operation-help h2")).to_have_text("Как пользоваться")
            for tab in page.locator(".tool-tabs").first.locator("button").all() if page.locator(".tool-tabs").count() and page.locator(".tool-tabs").first.locator("button").count() and name in ["Другие операции","Метаданные","Звуковые дорожки"] else []:
                tab.click()
                expect(page.locator(".operation-help li")).to_have_count(4)
            assert page.evaluate("document.documentElement.scrollWidth<=innerWidth"),name
        def nav(name):
            page.locator(".sidebar").get_by_role("button",name=name,exact=True).click()
        def source():
            return page.get_by_role("textbox",name="Источник",exact=True)
        def queue():
            return page.locator(".generic-queue tbody tr")
        def drop(path):
            page.evaluate("(path)=>window.__emit('tauri://drag-enter',{paths:[path]})",path)
            expect(page.locator(".drop-overlay")).to_be_visible()
            page.evaluate("(path)=>window.__emit('tauri://drag-drop',{paths:[path]})",path)
            expect(page.locator(".drop-overlay")).to_have_count(0)
        nav("Пакетная задержка")
        page.get_by_role("button",name="Задержка вручную",exact=True).click()
        expect(page.get_by_role("button",name="Добавить",exact=True)).to_have_attribute("aria-pressed","true")
        page.get_by_role("button",name="Убрать",exact=True).click()
        page.get_by_role("spinbutton",name="Величина задержки в миллисекундах").fill("157")
        page.evaluate("window.__nextDialog='D:/one.mp3'")
        page.get_by_role("button",name="Файл",exact=True).click()
        expect(source()).to_have_value("D:/one.mp3")
        expect(queue()).to_have_count(1)
        assert page.evaluate("window.__requests.filter(r=>r.cmd==='scan_tool').at(-1).args.request.delay")==-157
        expect(page.get_by_role("button",name="Предпросмотр")).to_have_count(0)
        # Tabs and main menu remember their own independent source and sign.
        nav("Другие операции")
        page.get_by_role("button",name="Вставка / вырезка",exact=True).click()
        expect(source()).to_have_value("")
        edit_note=page.locator(".edit-options-row .form-informer")
        expect(edit_note).to_have_text("Вставить время в указанной позиции.")
        old_size=page.viewport_size
        for width in [930,1240,1920]:
            page.set_viewport_size({"width":width,"height":1080})
            assert edit_note.evaluate("(e)=>{const a=e.getBoundingClientRect(),b=e.closest('.edit-options-row').getBoundingClientRect();return Math.abs(a.left-b.left)<1&&Math.abs(a.right-b.right)<1}"),width
            assert page.locator(".edit-options-row").evaluate("(e)=>{const els=[e.querySelector('.delay-directions'),e.querySelector('.signed-input'),e.querySelector('.select-trigger'),e.querySelector(':scope > label input')];return Math.max(...els.map(el=>el.getBoundingClientRect().top))-Math.min(...els.map(el=>el.getBoundingClientRect().top))<2}"),width
        page.set_viewport_size(old_size)
        page.get_by_role("button",name="Вырезать",exact=True).click()
        expect(edit_note).to_have_text("Вырезать фрагмент в указанной позиции.")
        drop("D:/two.mp3")
        expect(queue()).to_have_count(1)
        assert page.evaluate("window.__requests.filter(r=>r.cmd==='scan_tool').at(-1).args.request.delay")==-1000
        nav("Кодирование видео")
        expect(source()).to_have_value("")
        drop("D:/movie.mkv")
        expect(queue()).to_have_count(1)
        nav("Другие операции")
        expect(source()).to_have_value("D:/two.mp3")
        nav("Пакетная задержка")
        page.get_by_role("button",name="Задержка вручную",exact=True).click()
        expect(source()).to_have_value("D:/one.mp3")
        expect(page.get_by_role("button",name="Убрать",exact=True)).to_have_attribute("aria-pressed","true")
        page.get_by_role("button",name="Удалить из очереди D:/one.mp3",exact=True).click()
        expect(source()).to_have_value("")
        expect(queue()).to_have_count(0)
        # Folder retains the source until the last visible job is removed.
        drop("D:/folder")
        expect(queue()).to_have_count(2)
        page.get_by_role("button",name="Удалить из очереди a.mp3",exact=True).click()
        expect(queue()).to_have_count(1)
        expect(source()).to_have_value("D:/folder")
        page.get_by_role("button",name="Добавить",exact=True).click()
        expect(queue()).to_have_count(1)
        assert page.evaluate("window.__requests.filter(r=>r.cmd==='scan_tool').at(-1).args.request.delay")==157
        page.get_by_role("button",name="Запустить",exact=True).click()
        expect(queue()).to_contain_text("Готово")
        assert page.evaluate("window.__requests.filter(r=>r.cmd==='run_tool').at(-1).args.selected.length")==1
        page.get_by_role("button",name="Удалить из очереди b.mp3",exact=True).click()
        expect(source()).to_have_value("")
        # Stale scan responses must not resurrect cleared/changed queues.
        source().fill("D:/slow")
        page.wait_for_timeout(350)
        page.get_by_role("button",name="Очистить",exact=True).click()
        page.wait_for_timeout(800)
        expect(queue()).to_have_count(0)
        expect(source()).to_have_value("")
        source().fill("D:/slow")
        page.wait_for_timeout(350)
        source().fill("D:/fresh.mp3")
        expect(queue()).to_have_count(1)
        page.wait_for_timeout(800)
        expect(queue()).to_contain_text("fresh.mp3")
        source().fill("")
        expect(queue()).to_have_count(0)
        expect(page.get_by_role("button",name="Запустить",exact=True)).to_be_disabled()
        # Batch uses the same auto-plan/removal semantics.
        nav("Пакетная задержка")
        page.locator(".tool-tabs").get_by_role("button",name="Пакетная задержка",exact=True).click()
        family=page.get_by_role("combobox",name="Тип обработки")
        method=page.get_by_role("combobox",name="Способ обработки")
        expect(family).to_contain_text("Без перекодирования")
        method.click()
        expect(page.get_by_role("option",name="FFmpeg · AAC-LC / MP3 (кадры)")).to_be_visible()
        page.get_by_role("option",name="FFmpeg · AAC-LC / MP3 (кадры)").click()
        expect(page.locator(".batch-mode-help")).to_contain_text("MP3")
        assert page.locator(".batch-mode-help .form-informer-success").count()==1
        assert page.locator(".batch-mode-help .form-informer").first.evaluate("(e)=>getComputedStyle(e).borderLeftColor") != page.locator(".form-informer-success").evaluate("(e)=>getComputedStyle(e).borderLeftColor")
        family.click()
        page.get_by_role("option",name="Перекодирование",exact=True).click()
        method.click()
        expect(page.get_by_role("option",name="QAAC · M4A")).to_be_visible()
        expect(page.get_by_role("option",name="FFmpeg · AAC-LC / MP3 (кадры)")).to_have_count(0)
        page.get_by_role("option",name="QAAC · M4A").click()
        expect(page.locator(".batch-mode-help")).to_contain_text("TVBR")
        family.click()
        page.get_by_role("option",name="Без перекодирования",exact=True).click()
        drop("D:/batch")
        expect(page.locator(".queue tbody tr")).to_have_count(2)
        page.get_by_role("button",name="Удалить из очереди a.mp3",exact=True).click()
        expect(page.locator("#root")).to_have_value("D:/batch")
        page.get_by_role("button",name="Удалить из очереди b.mp3",exact=True).click()
        expect(page.locator("#root")).to_have_value("")
        expect(page.locator(".queue tbody tr")).to_have_count(0)
        page.locator("#root").fill("D:/slow")
        page.wait_for_timeout(350)
        page.locator("#root").fill("")
        page.wait_for_timeout(800)
        expect(page.locator(".queue tbody tr")).to_have_count(0)
        nav("Кодирование видео")
        expect(source()).to_have_value("D:/movie.mkv")
        page.get_by_role("button",name="Очистить источник",exact=True).click()
        expect(queue()).to_have_count(0)
        page.evaluate("window.__emit('tauri://drag-drop',{paths:['D:/1.mkv','D:/2.mkv']})")
        expect(page.locator(".alert")).to_contain_text("один файл или одну папку")
        nav("Пакетная задержка")
        page.get_by_role("button",name="Задержка вручную",exact=True).click()
        drop("D:/folder")
        expect(queue()).to_have_count(2)
        for width in [930,1240,1920]:
            page.set_viewport_size({"width":width,"height":850})
            assert page.evaluate("document.documentElement.scrollWidth<=innerWidth"),width
        page.screenshot(path=str(root.parent/"queue-v0.2.4.png"),full_page=True)
        page.set_viewport_size({"width":1920,"height":1080})
        page.get_by_role("button",name="Очистить",exact=True).click()
        page.get_by_role("button",name="Кодирование аудио",exact=True).click()
        expect(page.locator("h1")).to_have_text("Кодирование аудио")
        fmt=page.get_by_role("combobox",name="Формат файла")
        fmt.click()
        expect(page.get_by_role("option")).to_have_count(2)
        fmt.press("ArrowDown")
        fmt.press("Enter")
        expect(fmt).to_contain_text("mka")
        fmt.click()
        expect(page.get_by_role("listbox")).to_be_visible()
        fmt.press("Escape")
        expect(page.get_by_role("listbox")).to_have_count(0)
        nav("FPS аудио")
        fps=page.get_by_role("combobox",name="Исходный FPS")
        fps.press("ArrowDown")
        expect(page.get_by_role("option")).to_have_count(8)
        page.get_by_role("option",name="25.000 FPS",exact=True).click()
        expect(fps).to_have_value("25.000")
        fps.fill("24.500")
        expect(fps).to_have_value("24.500")
        page.get_by_role("combobox",name="Формат результата").click()
        expect(page.get_by_role("option")).to_have_count(7)
        page.get_by_role("option",name="WAV · PCM").click()
        drop("D:/sample.wav")
        expect(queue()).to_have_count(1)
        req=page.evaluate("window.__requests.filter(r=>r.cmd==='scan_tool').at(-1).args.request")
        assert req["format"]=="wav" and req["from_fps"]=="24.500",req
        nav("Кодирование видео")
        page.get_by_role("combobox",name="Пресет").click()
        page.get_by_role("option",name="HEVC · Main10 CQ15 (P7)").click()
        expect(page.get_by_role("spinbutton",name="CQ (1–51)")).to_have_value("15")
        for width in [930,1240,1920,2560]:
            page.set_viewport_size({"width":width,"height":850})
            for name in names[:-1]:
                nav(name)
                tabs=page.locator(".tool-tabs").first.locator("button") if name in ["Другие операции","Метаданные","Звуковые дорожки"] else None
                for i in range(tabs.count() if tabs else 1):
                    if tabs: tabs.nth(i).click()
                    assert page.evaluate("document.documentElement.scrollWidth<=innerWidth"),(width,name)
                    assert page.locator("select").count()==0
                    heights=page.locator(".select-trigger, .source-row>input, .tool-options fieldset>label>input:not([type=checkbox]), .signed-input").evaluate_all("(els)=>els.map(e=>e.getBoundingClientRect().height)")
                    assert all(abs(h-42)<1 for h in heights),(name,heights)
                    for select in page.locator("button.select-trigger").all():
                        select.click()
                        expect(page.get_by_role("listbox")).to_be_visible()
                        select.press("Escape")
                    if page.locator(".signed-delay").count():
                        boxes=page.locator(".delay-directions,.signed-input").evaluate_all("(els)=>els.map(e=>e.getBoundingClientRect().top)")
                        assert abs(boxes[0]-boxes[1])<1,boxes
                    if page.locator(".queue th.check input").count():
                        assert page.locator(".queue th.check input").evaluate("(e)=>{const a=e.getBoundingClientRect(),b=e.parentElement.getBoundingClientRect();return Math.abs(a.top+a.height/2-b.top-b.height/2)<1&&Math.abs(a.left+a.width/2-b.left-b.width/2)<1}")
        page.get_by_role("button",name="Главная",exact=True).click()
        assert page.evaluate("document.documentElement.scrollWidth<=innerWidth")

        page.get_by_role("button",name="Настройки",exact=True).click()
        expect(page.get_by_role("tab",name="Общее")).to_be_visible()
        expect(page.locator(".operation-help")).to_have_count(0)
        expect(page.locator(".tool-version").first).to_contain_text("3.34")
        page.get_by_role("button",name="Проверить обновление ffmpeg").click()
        assert page.evaluate("window.__requests.filter(r=>r.cmd==='open_tool_update').at(-1).args.tool")=="ffmpeg"
        page.get_by_role("tab",name="Аудио").click()
        expect(page.locator("#quality")).to_be_visible()
        expect(page.locator(".preferences .form-informer")).to_have_count(3)
        for width in [930,1240,1920]:
            page.set_viewport_size({"width":width,"height":1080})
            assert page.locator(".preference-divider").evaluate("(e)=>{const a=e.getBoundingClientRect(),b=e.closest('.panel').getBoundingClientRect();return a.left>=b.left && a.right<=b.right && a.left-b.left<=2 && b.right-a.right<=2}"),width
        page.set_viewport_size({"width":1920,"height":1080})

        page.get_by_role("tab",name="Общее").click()
        for width in [930,1240,1920,2560]:
            page.set_viewport_size({"width":width,"height":1080})
            boxes=page.locator(".preferences").evaluate_all("(els)=>els.map(e=>({left:e.getBoundingClientRect().left,right:e.getBoundingClientRect().right}))")
            sidebar=page.locator(".sidebar").bounding_box()["width"]
            assert all(abs((b["left"]-sidebar)-(width-b["right"]))<2 for b in boxes), (width,boxes)
            assert all(b["right"]-b["left"]<=1450 for b in boxes), (width,boxes)
            assert page.evaluate("document.documentElement.scrollWidth<=innerWidth"),width
        page.set_viewport_size({"width":1920,"height":1080})
        page.get_by_role("button",name="Проверить пути",exact=True).click()
        expect(page.get_by_role("button",name="Проверка путей…")).to_be_disabled()
        expect(page.locator(".spinning")).to_be_visible()
        expect(page.locator(".check-feedback.success")).to_contain_text("все 5")
        page.screenshot(path=str(root.parent/"settings-success.png"),full_page=True)
        page.locator("#qaac").fill(r"G:\missing\qaac64.exe")
        expect(page.locator(".check-feedback")).to_have_count(0)
        expect(page.locator('label[for="qaac"]')).to_contain_text("Не проверен")
        page.get_by_role("button",name="Проверить пути",exact=True).click()
        expect(page.locator(".check-feedback.warning")).to_contain_text("4 из 5")
        expect(page.locator(".check-feedback.warning")).to_contain_text("qaac")
        expect(page.locator('label[for="qaac"]')).to_contain_text("Не найден")
        page.evaluate("window.__checkMode='error'")
        page.get_by_role("button",name="Проверить пути",exact=True).click()
        expect(page.locator(".check-feedback.error")).to_contain_text("Test IPC error")
        page.evaluate("window.__checkMode='ok'")
        page.locator("#qaac").fill(r"C:\Media Tools\Qaac\qaac64.exe")
        page.get_by_role("button",name="Сохранить настройки",exact=True).click()
        expect(page.locator(".app-toast").filter(has_text="Настройки сохранены")).to_be_visible()
        expect(page.locator(".save span[role=status]")).to_have_count(0)
        expect(page.locator(".check-feedback.success")).to_contain_text("все 5")
        nav("Пакетная задержка")
        page.locator(".tool-tabs").get_by_role("button",name="Пакетная задержка",exact=True).click()
        page.screenshot(path=str(root.parent/"delay.png"),full_page=True)
        nav("Пакетная задержка")
        page.get_by_role("button",name="Задержка вручную",exact=True).click()
        assert page.locator(".delay-directions button").evaluate_all("(els)=>els.every(e=>Math.abs(e.getBoundingClientRect().width-42)<1)")
        assert page.locator(".delay-sign svg").evaluate("(e)=>{const a=e.getBoundingClientRect(),b=e.closest('.signed-input').getBoundingClientRect();return Math.abs(a.top+a.height/2-b.top-b.height/2)<1}")
        page.evaluate("window.__nextDialog='D:/manual_delay.bat'")
        page.get_by_role("button",name="Скачать BAT").click()
        expect(page.locator(".app-toast").filter(has_text="BAT сохранён").first).to_be_visible()
        assert bytes(page.evaluate("window.__requests.filter(r=>r.cmd==='save_original_bat').at(-1).args.bytes")) == (root/"src/bat/manual_delay.bat").read_bytes()
        nav("Звуковые дорожки")
        page.get_by_role("button",name="Удаление аудио",exact=True).click()
        expect(page.get_by_role("combobox",name="Контейнер результата")).to_contain_text("Как у источника")
        drop("D:/video.mp4")
        expect(queue()).to_have_count(1)
        req=page.evaluate("window.__requests.filter(r=>r.cmd==='scan_tool').at(-1).args.request")
        assert req["kind"]=="remove_audio" and req["format"]=="source" and req["keep_other"] is False,req
        nav("Настройки")
        page.get_by_role("tab",name="Внешний вид").click()
        expect(page.locator(".theme-swatch")).to_have_count(8)
        page.get_by_role("button",name="Лавандовый",exact=True).click()
        assert page.evaluate("getComputedStyle(document.documentElement).getPropertyValue('--accent').trim()")=="#b6a1f0"
        assert page.evaluate("localStorage.getItem('dub-theme')")=="lavender"
        page.get_by_role("button",name="Мятный",exact=True).click()
        page.get_by_role("button",name="Янтарный",exact=True).click()
        page.get_by_role("tab",name="Общее").click()
        assert page.locator(".health.good").first.evaluate("(e)=>getComputedStyle(e).color")== "rgb(242, 193, 108)"
        page.get_by_role("tab",name="Аудио").click()
        assert page.locator("#quality").evaluate("(e)=>getComputedStyle(e).borderTopWidth==='0px'")
        page.get_by_role("tab",name="Внешний вид").click()
        page.get_by_role("button",name="Мятный",exact=True).click()
        nav("Пакетная задержка")
        page.get_by_role("button",name="Создать папки из списка").click()
        page.evaluate("window.__nextDialog='D:/delays.txt'")
        page.locator(".source-row").get_by_role("button",name="Файл",exact=True).click()
        expect(page.locator("textarea")).to_have_value("+120\n-157")
        expect(page.locator(".operation-help li")).to_have_count(4)
        nav("Кодирование видео")
        page.get_by_role("combobox",name="GPU Decode").click()
        page.get_by_role("option",name="cuda",exact=True).click()
        page.get_by_role("combobox",name="Формат результата").click()
        page.get_by_role("option",name="MP4",exact=True).click()
        expect(page.locator("#encode-command")).to_have_value(re.compile("-hwaccel cuda"))
        expect(page.locator("#encode-command")).to_have_value(re.compile(".mp4"))
        page.get_by_role("button",name="Тестирование пресета").click()
        expect(page.get_by_role("dialog",name="Ошибка тестирования пресета")).to_be_visible()
        expect(page.locator(".preset-error-log")).to_contain_text("Cannot load CUDA driver")
        page.get_by_role("button",name="Закрыть ошибку").click()
        page.get_by_role("button",name="Ошибка",exact=True).click()
        expect(page.get_by_role("dialog",name="Ошибка тестирования пресета")).to_be_visible()
        page.get_by_role("button",name="Закрыть ошибку").click()
        page.get_by_role("combobox",name="GPU Decode").click()
        page.get_by_role("option",name="none (CPU)",exact=True).click()
        page.get_by_role("button",name="Тестирование пресета").click()
        expect(page.locator(".preset-success")).to_be_visible()
        page.get_by_role("combobox",name="Пресет").click()
        page.get_by_role("option",name="+ Создать свой пресет").click()
        expect(page.get_by_role("combobox",name="Пресет")).to_contain_text("Создание пресета")
        expect(page.locator("#encode-command")).to_have_count(0)
        page.get_by_role("textbox",name="Название пресета").fill("Несохранённый")
        page.get_by_role("combobox",name="Пресет").click()
        page.get_by_role("option",name=re.compile("Balanced CQ18")).first.click()
        expect(page.get_by_role("dialog",name="Несохранённые изменения")).to_be_visible()
        page.get_by_role("dialog",name="Несохранённые изменения").get_by_role("button",name="Отмена",exact=True).click()
        expect(page.get_by_role("textbox",name="Название пресета")).to_have_value("Несохранённый")
        page.get_by_role("combobox",name="Пресет").click()
        page.get_by_role("option",name=re.compile("Balanced CQ18")).first.click()
        page.get_by_role("button",name="Да, выйти").click()
        expect(page.locator("#encode-command")).to_be_visible()
        # Edit a built-in preset, test the edited command, save only after confirmation.
        cmd=page.locator("#encode-command")
        expect(cmd).to_have_value(re.compile("-cq 18"))
        cmd.fill(cmd.input_value().replace("-cq 18","-cq 19"))
        page.get_by_role("button",name="Тестирование пресета").click()
        expect(page.locator(".preset-success")).to_be_visible()
        assert page.evaluate("window.__requests.filter(r=>r.cmd==='test_encode').at(-1).args.request.custom_args")=="-cq 19"
        page.get_by_role("button",name="Сохранить в пресете").click()
        expect(page.get_by_role("dialog",name="Замена пресета")).to_be_visible()
        page.get_by_role("button",name="Да, заменить").click()
        expect(cmd).to_have_value(re.compile("-cq 19"))
        page.get_by_role("combobox",name="Пресет").click()
        page.get_by_role("option",name="+ Создать свой пресет").click()

        page.get_by_role("textbox",name="Название пресета").fill("Мой HEVC")
        page.get_by_role("combobox",name="Кодек").click()
        page.get_by_role("option",name="HEVC NVENC").click()
        page.get_by_role("textbox",name="Параметры кодирования").fill("-preset p7 -cq 17")
        page.get_by_role("button",name="Сохранить пресет").click()
        expect(page.get_by_role("combobox",name="Пресет")).to_contain_text("Мой HEVC")
        expect(page.locator("#encode-command")).to_have_value(re.compile("-cq 17"))
        assert page.evaluate("JSON.parse(localStorage.getItem('dub-video-presets')).find(p=>p.id.startsWith('custom-')).name")== "Мой HEVC"
        page.get_by_role("button",name="Изменить",exact=True).click()
        page.get_by_role("textbox",name="Параметры кодирования").fill("-preset p5 -cq 20")
        page.get_by_role("button",name="Сохранить пресет").click()
        expect(page.locator("#encode-command")).to_have_value(re.compile("-cq 20"))
        page.screenshot(path=str(root.parent/"encode-v0.3.5.png"))
        nav("Кодирование аудио")
        page.get_by_role("combobox",name="Формат кодирования").click()
        page.get_by_role("option",name="LC-AAC",exact=True).click()
        page.get_by_role("combobox",name="Инструмент кодирования").click()
        page.get_by_role("option",name="FFmpeg",exact=True).click()
        page.get_by_role("combobox",name="Режим кодирования").click()
        page.get_by_role("option",name="VBR · качество").click()
        page.get_by_role("spinbutton",name="Качество AAC (1–5)").fill("3")
        drop("D:/sample.wav")
        expect(queue()).to_have_count(1)
        assert page.evaluate("window.__requests.filter(r=>r.cmd==='scan_tool').at(-1).args.request.ffmpeg_quality")==3
        page.get_by_role("combobox",name="Формат кодирования").click()
        page.get_by_role("option",name="AC3 · Dolby Digital").click()
        page.get_by_role("combobox",name="Режим кодирования").click()
        expect(page.get_by_role("option",name="VBR · качество")).to_have_count(0)
        page.get_by_role("option",name="Smart HQ · по числу каналов").click()
        expect(queue()).to_have_count(1)
        assert page.evaluate("window.__requests.filter(r=>r.cmd==='scan_tool').at(-1).args.request.ffmpeg_mode")=="smart_hq"

        nav("MKV Merge")
        expect(page.get_by_role("tab")).to_have_count(6)
        def mt(name): page.get_by_role("tab",name=name,exact=True).click()
        def load_mux(kind,path):
            page.locator("#mux-source-"+kind).fill(path)
            page.get_by_role("button",name="Загрузить по пути").click()
            expect(page.locator(".mux-fields")).to_be_enabled()
        expect(page.get_by_role("button",name="Скачать BAT")).to_have_count(0)
        assert page.locator(".operation-help").evaluate("(e)=>e.getBoundingClientRect().top>document.querySelector('.mux-table').getBoundingClientRect().bottom")
        page.get_by_role("combobox",name="Фильтр видео").click()
        page.get_by_role("option",name="MKV",exact=True).click()
        page.get_by_role("option",name="MP4",exact=True).click()
        expect(page.get_by_role("combobox",name="Фильтр видео")).to_contain_text("MKV, MP4")
        page.get_by_role("combobox",name="Фильтр видео").press("Escape")
        page.get_by_role("combobox",name="FPS видео").click()
        page.get_by_role("option",name="23.976p",exact=True).click()
        load_mux("video","D:/many")
        expect(page.locator(".mux-video-scroll tbody tr")).to_have_count(13)
        assert page.locator(".mux-video-scroll").evaluate("(e)=>e.scrollHeight<=e.clientHeight+1 && getComputedStyle(e).maxHeight==='none'")
        # The navigation remains stable while the work area scrolls independently.
        before=page.locator(".sidebar .nav svg").evaluate_all("(es)=>es.map(e=>[e.getBoundingClientRect().x,e.getBoundingClientRect().y])")
        page.locator("main").evaluate("(e)=>e.scrollTop=e.scrollHeight")
        after=page.locator(".sidebar .nav svg").evaluate_all("(es)=>es.map(e=>[e.getBoundingClientRect().x,e.getBoundingClientRect().y])")
        assert before==after,(before,after)
        mt("Аудио")
        expect(page.locator(".mux-match-row")).to_have_count(13)
        assert page.locator(".mux-match-scroll").evaluate("(e)=>e.scrollHeight<=e.clientHeight+1")
        mt("Видео")
        load_mux("video","D:/video")
        assert page.evaluate("window.__requests.filter(r=>r.cmd==='mux_list').at(-1).args.filter")=="mkv,mp4"
        expect(page.locator(".mux-table tbody tr")).to_have_count(2)
        page.get_by_role("button",name="Инфо о видео 01.mkv").click()
        expect(page.get_by_role("dialog",name="Дорожки видео")).to_be_visible()
        expect(page.get_by_role("dialog",name="Дорожки видео").locator(".track-info")).to_have_count(3)
        page.wait_for_timeout(200)
        page.screenshot(path=str(root.parent/"video-info-v0.3.4.png"))
        page.get_by_role("button",name="Закрыть информацию о видео").click()
        page.locator(".mux-table tbody tr").first.click()
        page.get_by_role("button",name="Изменить исходные дорожки").click()
        expect(page.locator(".old-track-row")).to_have_count(3)
        page.get_by_role("button",name="Закрыть информацию о видео").click()
        mt("Аудио")
        expect(page.locator(".operation-help")).to_be_visible()
        page.get_by_role("combobox",name="Группа дорожек:",exact=False).click()
        page.get_by_role("option",name="+ Новая группа").click()
        expect(page.locator(".app-toast").filter(has_text="Создана")).to_be_visible()
        page.get_by_role("button",name="Удалить группу").click()
        expect(page.locator(".app-toast").filter(has_text="Группа удалена")).to_be_visible()
        load_mux("audio","D:/audio")
        expect(page.locator(".mux-match-row")).to_have_count(2)
        expect(page.locator(".mux-match-row").first.locator("button")).to_have_count(0)
        page.locator(".mux-match-row").first.click()
        page.get_by_role("button",name="Дорожка ниже").click()
        expect(page.locator(".mux-match-row").nth(1)).to_contain_text("01.flac")
        page.get_by_role("button",name="Дорожка выше").click()
        page.get_by_role("button",name="Удалить соответствие").click()
        expect(page.locator(".mux-match-row").first).not_to_contain_text("01.flac")
        expect(page.locator(".mux-match-row").first).to_contain_text("02.flac")
        expect(page.get_by_role("button",name="Выбрать файл сопоставления")).to_have_count(0)
        load_mux("audio","D:/audio")
        page.locator(".mux-match-row").first.click()
        page.get_by_role("button",name="В конец списка",exact=True).click()
        expect(page.locator(".mux-match-row").nth(1)).to_contain_text("01.flac")
        page.get_by_role("button",name="В начало списка",exact=True).click()
        expect(page.locator(".mux-match-row").first).to_contain_text("01.flac")
        page.get_by_role("combobox",name="Группа дорожек:",exact=False).click()
        page.get_by_role("option",name="+ Новая группа").click()
        load_mux("audio","D:/audio2/"+"long-folder-name-"*16)
        expect(page.get_by_role("combobox",name="Группа дорожек:",exact=False)).to_contain_text("Аудио 2")
        page.get_by_role("combobox",name="Язык дорожки").click()
        if page.get_by_role("option",name="Русский",exact=True).get_attribute("aria-selected")=="true":page.get_by_role("option",name="Русский",exact=True).click()
        page.get_by_role("option",name="Русский",exact=True).click()
        page.get_by_role("combobox",name="Язык дорожки").press("Escape")
        page.get_by_role("button",name="Убрать",exact=True).click()
        page.get_by_role("spinbutton",name="Величина задержки в миллисекундах").fill("125")
        expect(page.get_by_role("button",name="Параметры файла",exact=True)).to_have_count(0)
        page.screenshot(path=str(root.parent/"mux-matching-v0.3.3.png"),full_page=True)
        mt("Субтитры")
        load_mux("subtitles","D:/subs")
        expect(page.locator(".mux-match-row")).to_have_count(2)
        expect(page.get_by_role("combobox",name="Сжатие")).to_be_visible()
        mt("Главы")
        expect(page.locator(".mux-fields>.source").get_by_label("Удалить старые главы",exact=False)).to_be_visible()
        load_mux("chapters","D:/chapters")
        mt("Вложения")
        load_mux("attachment","D:/fonts")
        expect(page.get_by_label("Индивидуальные вложения")).to_have_count(0)
        expect(page.locator(".attachment-list .attach-item")).to_have_count(2)
        page.get_by_role("combobox",name="Добавлять вложения").click()
        page.get_by_role("option",name="К конкретным сериям").click()
        page.get_by_role("textbox",name="Номера серий").fill("1-2, 2")
        expect(page.locator(".range-error")).to_have_count(0)
        page.get_by_role("textbox",name="Номера серий").fill("3")
        expect(page.locator(".range-error")).to_be_visible()
        mt("Объединение")
        expect(page.get_by_role("button",name="Сформировать очередь")).to_be_disabled()
        mt("Вложения")
        page.get_by_role("textbox",name="Номера серий").fill("1, 1-1")
        expect(page.locator(".range-error")).to_have_count(0)
        page.screenshot(path=str(root.parent/"mux-attachments-v0.3.3.png"),full_page=True)
        mt("Объединение")
        page.get_by_role("button",name="Настройки MKV Merge",exact=True).click()
        expect(page.get_by_role("dialog",name="Настройки MKV Merge")).to_be_visible()
        page.get_by_role("button",name="Добавить профиль").click()
        page.get_by_role("textbox",name="Название профиля").fill("Тестовый")
        page.get_by_role("tab",name="Папки",exact=True).click()
        page.locator("#mux-pref-destination").fill("D:/out")
        page.get_by_role("button",name="По умолчанию",exact=True).click()
        dialog=page.get_by_role("dialog",name="Настройки MKV Merge")
        dialog.get_by_role("tab",name="Форматы",exact=True).click()
        for height in [1080,720,540]:
            page.set_viewport_size({"width":1450,"height":height})
            combo=dialog.get_by_role("combobox",name="Аудио",exact=True)
            combo.click()
            popup=page.locator(".select-menu:popover-open")
            expect(popup).to_be_visible()
            assert popup.evaluate("""e=>{const r=e.getBoundingClientRect();const hit=document.elementFromPoint(r.left+r.width/2,r.bottom-12);return r.top>=0&&r.bottom<=innerHeight+1&&r.right<=innerWidth&&e.contains(hit)}""")
            combo.press("End")
            combo.press("Escape")
            expect(popup).to_have_count(0)
            expect(dialog).to_be_visible()
        page.set_viewport_size({"width":1920,"height":1080})
        dialog.get_by_role("combobox",name="Видео",exact=True).click()
        dialog.get_by_role("option",name="AVI",exact=True).click()
        dialog.get_by_role("combobox",name="Видео",exact=True).press("Escape")
        dialog.get_by_role("combobox",name="Субтитры",exact=True).click()
        dialog.get_by_role("option",name="ASS",exact=True).click()
        dialog.get_by_role("combobox",name="Субтитры",exact=True).press("Escape")
        dialog.get_by_role("tab",name="Звуковые дорожки",exact=True).click()
        dialog.get_by_role("combobox",name="Язык аудио по умолчанию").click()
        dialog.get_by_role("option",name="Английский",exact=True).click()

        dialog.get_by_role("tab",name="Общее",exact=True).click()
        page.get_by_role("combobox",name="MKVToolNix",exact=True).click()
        page.get_by_role("option",name="Отдельная установка").click()
        page.get_by_role("textbox",name="Путь к mkvmerge").fill("D:/tools/mkvmerge.exe")
        page.get_by_label("Выбирать профиль при первом открытии MKV Merge").check()
        page.get_by_label("Применить выбранный профиль к текущей сессии",exact=False).check()
        page.screenshot(path=str(root.parent/"mux-settings-v0.3.3.png"),full_page=True)
        page.get_by_role("button",name="Сохранить настройки MKV").click()
        expect(page.locator("#mux-dest")).to_have_value("D:/out")
        assert page.evaluate("JSON.parse(localStorage.getItem('dub-mux-settings-v1')).profiles[1].name")=="Тестовый"
        mt("Видео")
        expect(page.get_by_role("combobox",name="Фильтр видео")).to_contain_text("MKV, MP4")
        mt("Аудио")
        expect(page.get_by_role("combobox",name="Язык дорожки")).to_contain_text("Английский")
        page.get_by_role("combobox",name="Группа дорожек:",exact=False).click()
        page.get_by_role("option",name="Аудио 2",exact=True).click()
        expect(page.get_by_role("combobox",name="Язык дорожки")).to_contain_text("Русский")
        mt("Субтитры")
        expect(page.get_by_role("combobox",name="Форматы субтитров")).to_contain_text("ASS")
        mt("Объединение")
        expect(page.locator(".panel.log")).to_have_count(0)
        title=page.get_by_role("textbox",name="Новый заголовок")
        expect(title).to_be_disabled()
        assert title.locator("..").evaluate("(e)=>getComputedStyle(e).opacity")=="0.6"
        help_note=page.locator(".mux-title-fields + .form-informer")
        expect(help_note).to_contain_text("%source%")
        assert "Необязательно" not in help_note.inner_text()
        assert help_note.evaluate("(e)=>getComputedStyle(e).fontWeight")=="400"
        assert abs(help_note.bounding_box()["width"]-page.locator(".mux-title-fields").bounding_box()["width"])<2
        page.get_by_role("combobox",name="Заголовок MKV").click()
        page.get_by_role("option",name="Задать заголовок").click()
        expect(title).to_be_enabled()
        assert title.locator("..").evaluate("(e)=>getComputedStyle(e).opacity")=="1"
        page.get_by_role("combobox",name="Заголовок MKV").click()
        page.get_by_role("option",name="Как в источнике").click()
        expect(title).to_be_disabled()
        page.get_by_role("combobox",name="Исходное аудио").click()
        expect(page.get_by_role("option",name="ID 1",exact=True)).to_be_visible()
        expect(page.get_by_role("option",name="ID 4",exact=True)).to_have_count(0)
        expect(page.get_by_role("option",name="Studio, A",exact=True)).to_be_visible()
        page.get_by_role("option",name="ID 1",exact=True).click()
        page.get_by_role("option",name="Studio, A",exact=True).click()
        page.get_by_role("option",name="Японский",exact=True).click()
        page.get_by_role("option",name="Original",exact=True).click()
        page.set_viewport_size({"width":1240,"height":1080})
        expect(page.get_by_role("combobox",name="Исходное аудио")).to_contain_text("Выбрано: 4")
        page.set_viewport_size({"width":1920,"height":1080})
        page.get_by_role("option",name="Удалить все",exact=True).click()
        expect(page.get_by_role("combobox",name="Исходное аудио")).to_contain_text("Удалить все")
        page.get_by_role("option",name="Сохранить все",exact=True).click()

        page.get_by_role("option",name="Японский",exact=True).click()
        page.get_by_role("combobox",name="Исходное аудио").press("Escape")
        page.get_by_role("combobox",name="Аудио по-умолчанию",exact=True).click()
        page.get_by_role("option",name="Studio, A",exact=True).click()
        page.get_by_role("combobox",name="Аудио по-умолчанию",exact=True).press("Escape")
        expect(page.locator(".mux-default-mode")).to_have_count(0)
        page.get_by_label("Сохранить журнал",exact=True).check()
        assert page.locator(".mux-output-flags input:checked").first.evaluate("(e)=>['grid','inline-grid'].includes(getComputedStyle(e).display) && getComputedStyle(e,'::after').display==='block'")
        assert page.locator(".mux-output-grid>.field").evaluate_all("(es)=>new Set(es.map(e=>Math.round(e.getBoundingClientRect().top))).size===1")
        page.screenshot(path=str(root.parent/"mux-v0.3.4.png"))


        page.get_by_role("button",name="Сформировать очередь").click()
        expect(page.locator(".mux-table tbody tr")).to_have_count(2)
        request=page.evaluate("window.__requests.filter(r=>r.cmd==='mux_plan').at(-1).args.request")
        assert len(request["videos"])==2 and len(request["groups"])==3 and len(request["chapters"])==2
        assert request["groups"][-1]["options"]["delay"]==-125
        assert page.evaluate("window.__requests.filter(r=>r.cmd==='mux_plan').at(-1).args.settings.tools.mkvmerge")=="D:/tools/mkvmerge.exe"
        assert request["fps"]=="24000/1001p" and request["audio_keep"]=="jpn" and request["keep_log"] is True
        assert request["groups"][-1]["options"]["language"]=="rus"
        assert request["audio_default"]=="name:"+("Studio, A".encode().hex()) and request["audio_forced"]==""
        expect(page.locator("#mux-dest")).to_be_disabled()
        expect(page.get_by_role("combobox",name="Исходное аудио")).to_be_disabled()
        expect(page.get_by_label("Добавить CRC32")).to_be_disabled()
        expect(page.get_by_role("button",name="Сформировать очередь")).to_be_disabled()
        mt("Аудио")
        expect(page.get_by_role("button",name="Удалить группу")).to_be_disabled()
        page.locator(".mux-match-row").first.press("Control+ArrowDown")
        expect(page.locator(".mux-match-row").first).to_contain_text("01.flac")
        mt("Объединение")
        expect(page.locator(".mux-job-queue tbody tr")).to_have_count(2)
        # Individual per-job modal changes the chosen row and keeps selection and queue.
        page.get_by_role("button",name="Параметры аудио 01.mkv").click()
        modal=page.get_by_role("dialog",name="Параметры дорожек задания")
        assert modal.evaluate("(e)=>e.offsetWidth")==620
        assert modal.evaluate("(e)=>e.scrollWidth<=e.clientWidth+1 && e.querySelector('.mux-settings-body').scrollWidth<=e.querySelector('.mux-settings-body').clientWidth+1")
        modal.get_by_role("combobox",name="Группа дорожек").click()
        modal.get_by_role("option",name="Аудио 2",exact=True).click()
        assert modal.evaluate("""e=>{const file=e.querySelector('.mux-job-file strong'), body=e.querySelector('.mux-settings-body'), input=e.querySelector('.mux-field input'); return file.scrollWidth>file.clientWidth && input.getBoundingClientRect().right<=body.getBoundingClientRect().right-5 && file.getBoundingClientRect().right<=body.getBoundingClientRect().right-5}""")
        modal.get_by_role("textbox",name="Название дорожки").fill("Studio override")
        modal.get_by_role("spinbutton",name="Величина задержки в миллисекундах").fill("321")
        page.screenshot(path=str(root.parent/"mux-job-v0.3.3.png"),full_page=True)
        modal.get_by_role("button",name="Применить",exact=True).click()
        expect(modal).to_have_count(0)
        expect(page.locator(".mux-job-queue tbody tr")).to_have_count(2)
        assert page.evaluate("window.__requests.filter(r=>r.cmd==='mux_plan').length")>=1

        assert len(request["attachments"])==0 and len(request["per_video_attachments"][0])==2 and request["per_video_attachments"][1]==[]
        page.screenshot(path=str(root.parent/"mux-v0.3.3.png"),full_page=True)
        page.locator(".mux-job-queue .section-head").get_by_role("button",name="Запустить",exact=True).click()
        request=page.evaluate("window.__requests.filter(r=>r.cmd==='mux_run').at(-1).args.request")
        assert request["groups"][-1]["overrides"][0]["delay"]==-321
        assert request["groups"][-1]["overrides"][0]["name"]=="Studio override"
        assert len(request["groups"][-1]["overrides"])==1
        expect(page.locator(".mux-job-progress").first).to_contain_text("37%")
        expect(page.get_by_role("progressbar").first).to_have_attribute("aria-valuenow","37")
        expect(page.locator(".mux-start")).to_have_count(2)
        for control in page.locator(".mux-start").all():expect(control).to_have_text("Обработка…")
        page.locator(".mux-job-queue .section-head").get_by_role("button",name="Пауза",exact=True).click()
        expect(page.get_by_role("button",name="Продолжить",exact=True)).to_have_count(2)
        page.get_by_role("button",name="Продолжить",exact=True).last.click()
        expect(page.locator(".mux-table tbody tr").last).to_contain_text("Готово")
        expect(page.locator("#mux-dest")).to_be_enabled()
        for width in [930,1240,1920]:
            page.set_viewport_size({"width":width,"height":850})
            for tabname in ["Видео","Аудио","Субтитры","Главы","Вложения","Объединение"]:
                mt(tabname)
                assert page.evaluate("document.documentElement.scrollWidth<=innerWidth"),(width,tabname)
        nav("Настройки")
        page.get_by_role("switch",name="Показывать журналы выполнения во всех инструментах").click()
        nav("Пакетная задержка")
        expect(page.locator(".panel.log")).to_be_visible()
        nav("Кодирование аудио")
        expect(page.locator(".panel.log")).to_be_visible()
        nav("MKV Merge")
        mt("Объединение")
        expect(page.locator(".panel.log")).to_be_visible()
        page.get_by_role("button",name="Очистить",exact=True).click()
        expect(page.locator("#mux-dest")).to_be_enabled()
        nav("Настройки")
        page.get_by_role("switch",name="Показывать журналы выполнения во всех инструментах").click()
        # The saved profile is offered on a fresh launch; choosing it restores the destination.
        page.reload()
        expect(page.locator("h1")).to_have_text("Главная")
        nav("MKV Merge")
        expect(page.get_by_role("dialog",name="Настройки MKV Merge")).to_be_visible()
        expect(page.get_by_role("combobox",name="Профиль",exact=True)).to_contain_text("Тестовый")
        page.get_by_role("button",name="Сохранить настройки MKV").click()
        mt("Объединение")
        expect(page.locator("#mux-dest")).to_have_value("D:/out")
        assert not errors,errors
        print("PASS: existing UI regression, signed control geometry, script export, themes, remove audio, MKV tabs/matching/overrides/profiles/attachments/queue/pause, widths and IPC mocks.")
        browser.close()
finally:
    server.terminate();server.wait(timeout=10)
