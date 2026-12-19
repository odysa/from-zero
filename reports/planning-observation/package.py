"""Package exact CSVs losslessly; retain raw hash manifest and redacted log hashes."""
import gzip,hashlib,json,shutil,sys
from pathlib import Path
raw,failed,out,shared=[Path(x).resolve() for x in sys.argv[1:]]
out.mkdir(parents=True,exist_ok=True)
manifest=[]
for label,source in [('run-2',raw),('failed-run-1',failed)]:
    dest=out/label;dest.mkdir(exist_ok=True)
    for f in sorted(source.iterdir()):
        if not f.is_file(): continue
        b=f.read_bytes(); name=f.name
        if f.suffix=='.csv':
            encoded=gzip.compress(b,mtime=0);name+=' .gz'.replace(' ',''); kind='lossless gzip'
        else:
            encoded=b.replace(str(raw.parent.parent).encode(),b'<workspace>').replace(b'/workspace/.local/bin/python3',b'python3');kind='private path redaction only'
        (dest/name).write_bytes(encoded)
        manifest.append({'source':label+'/'+f.name,'raw_sha256':hashlib.sha256(b).hexdigest(),'published':label+'/'+name,'published_sha256':hashlib.sha256(encoded).hexdigest(),'transform':kind})
(out/'HASHES.json').write_text(json.dumps(manifest,indent=2)+'\n')
shutil.copytree(out,shared,dirs_exist_ok=True)
print(len(manifest),'files packaged')
