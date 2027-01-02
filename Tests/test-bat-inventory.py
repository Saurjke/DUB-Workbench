from pathlib import Path
import base64, hashlib, json, runpy
root=Path(__file__).resolve().parents[1]
manifest=json.loads((root/'docs/original-bat-sha256.json').read_text(encoding='utf-8'))
assert len(manifest)==44
assert {p.name:hashlib.sha256(p.read_bytes()).hexdigest() for p in (root/'docs/original-bat').glob('*.bat')}==manifest
before={p.name:p.read_bytes() for p in (root/'src/bat').glob('*.bat')}
assert len(before)==18
runpy.run_path(str(root/'scripts/generate-bats.py'),run_name='__main__')
assert before=={p.name:p.read_bytes() for p in (root/'src/bat').glob('*.bat')},'Generated scripts must be reproducible'
for name,b in before.items():
 assert b.count(b'# DUB-PAYLOAD\r\n')==1 and b'\n' not in b.replace(b'\r\n',b'')
 s=b.decode('utf-8')
 assert 'DisableDelayedExpansion' in s and '[IO.File]::Move($temp,$destination)' in s and "'-nostdin','-n','-xerror'" in s
 assert 'ExecutionPolicy' not in s and 'Invoke-Expression' not in s
j=''.join(p.read_text(encoding='utf-8') for p in (root/'dist/assets').glob('*.js'))
assert all(base64.b64encode(b).decode() in j for b in before.values()),'Dist does not contain current BAT bytes'
assert all(base64.b64encode((root/'docs/original-bat'/n).read_bytes()).decode() not in j for n in manifest),'Originals should not be bundled'
print('PASS: 44 original hashes, 18 reproducible UTF-8/CRLF BATs, current production bundle, no originals in runtime bundle')
