# Date : 01/01/2027
# Exécuter après cargo test --release. Aucun basculement de bureau.
import msvcrt,threading,base64
import ctypes as c, os, subprocess as sp, uuid, pathlib
from ctypes import wintypes as w
u=c.WinDLL('user32',use_last_error=True)
k=c.WinDLL('kernel32',use_last_error=True)
for f in [u.GetProcessWindowStation,u.CreateWindowStationW,u.CreateDesktopW]:
 f.restype=w.HANDLE
def check(ret):
 if not ret: raise c.WinError(c.get_last_error())
target=pathlib.Path(os.environ.get("CARGO_TARGET_DIR","target"))
os.environ["MEDUSA_TEST_PREFS"]=str(target.resolve())
exe=max((target/"release").rglob("medusa-*.exe"),key=lambda x:x.stat().st_mtime).resolve()
class SI(c.Structure):
 _fields_=[('cb',w.DWORD),('res',w.LPWSTR),('desktop',w.LPWSTR),('rest',c.c_byte*128)]
class PI(c.Structure):
 _fields_=[('proc',w.HANDLE),('thread',w.HANDLE),('pid',w.DWORD),('tid',w.DWORD)]
failures=[]
for test in ["desktop","clipboard"]:
 orig=u.GetProcessWindowStation()
 name='TestCapture'+uuid.uuid4().hex
 private=test=="clipboard"
 if private:
  sta=u.CreateWindowStationW(name,0,0xF037F,None)
  check(sta)
  check(u.SetProcessWindowStation(w.HANDLE(sta)))
 try:
  desk=u.CreateDesktopW("Default" if private else name,None,None,0,0xF01FF,None)
  check(desk)
 finally:
  if private:check(u.SetProcessWindowStation(w.HANDLE(orig)))
 si=SI(); si.cb=104; si.desktop=name+'\\Default' if private else name
 pi=PI()
 os.environ["TEST_CAPTURE"]=name if private else "desktop"
 cmd=c.create_unicode_buffer(f'"{exe}" --ignored --exact checks::{test} --nocapture')
 rd,wr=os.pipe()
 os.set_handle_inheritable(msvcrt.get_osfhandle(wr),True)
 w.DWORD.from_buffer(si,60).value=0x100
 for offset in (88,96): w.HANDLE.from_buffer(si,offset).value=msvcrt.get_osfhandle(wr)
 before=u.GetClipboardSequenceNumber()
 check(k.CreateProcessW(None,cmd,None,None,True,0x08000000,None,None,c.byref(si),c.byref(pi)))
 os.close(wr)
 result=[]
 def drain():
  with os.fdopen(rd,"rb") as stream:result.append(stream.read())
 reader=threading.Thread(target=drain);reader.start()
 if k.WaitForSingleObject(w.HANDLE(pi.proc),20000)!=0:
  k.TerminateProcess(w.HANDLE(pi.proc),1)
  raise TimeoutError(test)
 code=w.DWORD();check(k.GetExitCodeProcess(w.HANDLE(pi.proc),c.byref(code)))
 print(test,code.value,'clipboard unchanged',u.GetClipboardSequenceNumber()==before)
 k.CloseHandle(w.HANDLE(pi.proc));k.CloseHandle(w.HANDLE(pi.thread));u.CloseDesktop(w.HANDLE(desk))
 if private:u.CloseWindowStation(w.HANDLE(sta))
 reader.join()
 for line in result[0].decode(errors="replace").splitlines():
  if line.startswith("PREVIEW "):
   _,label,payload=line.split()
   print("IMAGE",label,base64.b64encode(bytes.fromhex(payload)).decode())
  else:print(line)
 if code.value: failures.append(test)
if failures: raise RuntimeError(failures)
