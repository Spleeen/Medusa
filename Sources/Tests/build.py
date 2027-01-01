# Date : 01/01/2027
import pathlib,subprocess as sp,sys,os,uuid,tempfile,shutil
root=pathlib.Path(tempfile.gettempdir()).resolve()/("medusa-"+uuid.uuid4().hex)
guard=sp.Popen([sys.executable,"-B","-c","""
import sys,shutil,time,pathlib
p=pathlib.Path(sys.argv[1])
sys.stdin.read()
for _ in range(120):
 if not p.exists():break
 try:shutil.rmtree(p)
 except OSError:time.sleep(.25)
""",str(root)],stdin=sp.PIPE,creationflags=0x08000200)
try:
 root.mkdir()
 os.environ.update(TEMP=str(root),TMP=str(root),TMPDIR=str(root),CARGO_TARGET_DIR=str(root/"target"))
 # Avoid embedding absolute profile and temporary paths in released binaries.
 os.environ['CARGO_ENCODED_RUSTFLAGS']='\x1f'.join([
  f'--remap-path-prefix={pathlib.Path.home()}=/user',
  f'--remap-path-prefix={pathlib.Path.cwd()}=/src',
  f'--remap-path-prefix={root}=/build',
 ])
 for task in ("test","build"):
  args=["cargo",task,"--locked","--release"]
  if task=="test":args+=["--","--nocapture"]
  sp.run(args,check=True)
  if task=="test":sp.run([sys.executable,"-B","Tests/isolation.py"],check=True)
 pathlib.Path("../Build").mkdir(exist_ok=True)
 shutil.copyfile(root/"target/release/medusa.exe","../Build/Medusa 1.3.0.exe")
finally:
 guard.stdin.close()
 guard.wait()
 assert not root.exists()
