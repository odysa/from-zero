"""Resume an interrupted frozen panel without selecting outcomes or changing inputs.
Plan and combine are intended for a fresh named execution slot.
"""
import json,pathlib,sys,shutil,hashlib
SEEDS=(42,7,1234,2026,9001)
ORDER=[(seed,source,strategy,hire) for seed in SEEDS for source in (0,250,500,999) for strategy in range(3) for hire in (-1,0,1,2,3,4)]
def name(key):
 seed,source,strategy,hire=key
 return f"{seed}-{source}-{strategy}-control.ind4" if hire==-1 else f"{seed}-{source}-{strategy}-{hire}.ind5"
def read_groups(folder):
 with (folder/"days.csv").open("rb") as f:
  header=f.readline();fields=header.decode().strip().split(",");groups={};torn=0
  for raw in f:
   if not raw.endswith(b"\n"):torn+=1;continue
   vals=raw.decode().strip().split(",");assert len(vals)==len(fields)
   r=dict(zip(fields,vals));key=tuple(int(r[k]) for k in ("seed","source","strategy","hiring_seed"));assert key in ORDER
   group=groups.setdefault(key,[]);assert int(r["day"])==len(group)+1
   group.append(raw)
 return header,groups,torn
def make_plan(old):
 header,groups,torn=read_groups(old)
 retained=[];first=361
 for ordinal,key in enumerate(ORDER,1):
  if key[-1]==-1:continue
  if len(groups.get(key,()))!=1001 or not (old/name(key)).is_file():first=ordinal;break
  retained.append(key)
 return dict(first_ordinal=first,retained_treatments=len(retained),retained_keys=retained,torn_final_lines=torn,source=str(old.resolve()))
if __name__=="__main__":
 mode=sys.argv[1];old=pathlib.Path(sys.argv[2]);plan=make_plan(old)
 if mode=="plan":
  pathlib.Path(sys.argv[3]).write_text(json.dumps(plan,indent=2)+"\n");print(plan["first_ordinal"])
 elif mode=="combine":
  new=pathlib.Path(sys.argv[3]);dest=pathlib.Path(sys.argv[4]);dest.mkdir(parents=True,exist_ok=False)
  ha,a,ta=read_groups(old);b={};origins={};parts=sorted(new.glob("worker-*"));assert len(parts)==4
  for part in parts:
   hb,groups,tb=read_groups(part);assert ha==hb and tb==0
   for key,rows in groups.items():
    assert key not in b;b[key]=rows;origins[key]=part
  retained={tuple(k) for k in plan["retained_keys"]};provenance=[]
  with (dest/"days.csv").open("wb") as f:
   f.write(ha)
   for key in ORDER:
    origin=old if key in retained else origins[key];rows=a[key] if key in retained else b[key]
    assert len(rows)==1001,(key,len(rows));assert (origin/name(key)).is_file()
    f.writelines(rows);shutil.copyfile(origin/name(key),dest/name(key))
    # Every regenerated control must also reproduce any completed original control.
    if key[-1]==-1 and len(a.get(key,()))==1001 and (old/name(key)).is_file():
     assert a[key]==rows and (old/name(key)).read_bytes()==(origins[key]/name(key)).read_bytes(),key
    provenance.append(dict(key=key,source=str(origin.resolve()),save_sha256=hashlib.sha256((dest/name(key)).read_bytes()).hexdigest()))
  for filename in ("forks.csv","fork-firms.csv","selected-allocations.csv"):
   with (dest/filename).open("wb") as output:
    expected=None
    for part in parts:
     with (part/filename).open("rb") as input:
      h=input.readline()
      if expected is None:expected=h;output.write(h)
      else:assert h==expected
      shutil.copyfileobj(input,output)
  (dest/"COUNTS.txt").write_text("unique_paths=360\nunique_observer_byte_comparisons=360360\nall_controls_regenerated=60\n")
  (dest/"PROVENANCE.json").write_text(json.dumps(dict(plan=plan,paths=provenance,unique_paths=360,unique_days=360360),indent=2)+"\n")
  print(json.dumps(dict(retained_treatments=len(retained),regenerated_controls=60,new_treatments=300-len(retained),unique_paths=360,unique_days=360360)))
 else:raise ValueError(mode)
