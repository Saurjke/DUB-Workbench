"""Tab icons use their button color in both themes, without recoloring action icons."""
from pathlib import Path
exec(Path(__file__).with_name('test-ui.py').read_text(encoding='utf-8').split('server=subprocess.Popen',1)[0])
server=subprocess.Popen(['node',str(root/'node_modules/vite/bin/vite.js'),'preview','--host','127.0.0.1','--port','4194','--strictPort'],cwd=root,stdout=subprocess.DEVNULL,stderr=subprocess.DEVNULL)
try:
 for _ in range(80):
  try: urllib.request.urlopen('http://127.0.0.1:4194',timeout=1); break
  except Exception: time.sleep(.1)
 with sync_playwright() as p:
  browser=p.chromium.launch(executable_path=os.environ.get('CHROMIUM_PATH','/usr/bin/chromium'),headless=True,args=['--no-sandbox','--disable-background-networking'])
  groups='.operation-tabs,.mux-tabs,.mux-settings-tabs,.attachment-tabs,.settings-tabs,.sync-mode-tabs,.sync-segments,.preset-tabs'
  for theme in ['dark','light']:
   page=browser.new_page(viewport={'width':1280,'height':920})
   page.add_init_script(init)
   page.add_init_script(f"localStorage.setItem('dub-appearance','{theme}');")
   page.goto('http://127.0.0.1:4194')
   nav=page.locator('.sidebar')
   def assert_colors():
    errors=page.locator(groups).evaluate_all("""groups=>groups.flatMap(g=>Array.from(g.querySelectorAll('button>svg')).filter(svg=>getComputedStyle(svg).color!==getComputedStyle(svg.parentElement).color).map(svg=>svg.parentElement.textContent.trim()))""")
    assert not errors,(theme,errors)
   for name in ['Пакетная задержка','Другие операции','Метаданные','Звуковые дорожки','Audio Sync','Subtitle Sync','Chapter Sync','Настройки','MKV Merge']:
    nav.get_by_role('button',name=name,exact=True).click()
    group=page.locator(groups).first
    expect(group).to_be_visible()
    button=group.locator('button').last
    assert_colors()
    if button.is_enabled(): button.click(); assert_colors()
   page.locator('.mux-tabs button').first.click()
   expect(page.locator('.mux-tabs button').first).to_have_class('primary')
   assert_colors()
   folder=page.locator('button.secondary .lucide-folder-open-icon').first
   expect(folder).to_be_visible()
   assert folder.evaluate('e=>getComputedStyle(e).color!==getComputedStyle(e.parentElement).color'), 'Folder action icon lost its semantic color'
   page.locator('.heading.with-action button').click()
   expect(page.locator('.mux-settings-tabs')).to_be_visible()
   assert_colors()
   page.locator('.mux-settings-tabs button').last.click()
   assert_colors()
   page.close()
  browser.close()
  print('PASS: navigation and MKV modal tab icons in dark/light themes; folder action still colored.')
finally:
 server.terminate();server.wait(timeout=10)
