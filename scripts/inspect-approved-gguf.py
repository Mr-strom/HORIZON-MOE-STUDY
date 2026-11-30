"""Read only the approved GGUF metadata, with a 32 MiB position budget; never tensors."""
import json
import struct
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
MODEL = ROOT / 'models/qwen2.5-coder-1.5b-instruct-q4_k_m.gguf'
LIMIT = 32 * 1024 * 1024
FORMATS = {0:'B',1:'b',2:'H',3:'h',4:'I',5:'i',6:'f',7:'?',10:'Q',11:'q',12:'d'}

def inspect():
    with MODEL.open('rb') as f:
        def read(n):
            if n < 0 or f.tell() + n > LIMIT:
                raise ValueError('Metadata budget exceeded')
            b=f.read(n)
            if len(b)!=n: raise ValueError('Truncated metadata')
            return b
        def scalar(fmt): return struct.unpack('<'+fmt,read(struct.calcsize(fmt)))[0]
        def string(keep):
            n=scalar('Q')
            if n>1024*1024: raise ValueError('Metadata string too large')
            if keep:return read(n).decode('utf-8')
            if f.tell()+n>LIMIT: raise ValueError('Metadata budget exceeded')
            f.seek(n,1)
        def value(kind,keep):
            if kind==8:return string(keep)
            if kind==9:
                sub,count=scalar('I'),scalar('Q')
                if count>500000 or sub==9:raise ValueError('Invalid metadata array')
                for _ in range(count):value(sub,False)
                return '(array omitted)'
            if kind not in FORMATS:raise ValueError('Unknown GGUF type')
            return scalar(FORMATS[kind])
        if read(4)!=b'GGUF':raise ValueError('Not GGUF')
        version,tensors,count=scalar('I'),scalar('Q'),scalar('Q')
        if version!=3 or count>10000:raise ValueError('Unsupported/bounded metadata')
        selected={}
        for _ in range(count):
            key=string(True);kind=scalar('I')
            keep=key.startswith(('general.','qwen2.')) or key in ['tokenizer.chat_template','tokenizer.ggml.eos_token_id','tokenizer.ggml.bos_token_id','tokenizer.ggml.padding_token_id','tokenizer.ggml.add_bos_token','tokenizer.ggml.model','tokenizer.ggml.pre']
            result=value(kind,keep)
            if keep:selected[key]=result
        return dict(path=str(MODEL),bytes=MODEL.stat().st_size,gguf_version=version,tensor_count=tensors,metadata_count=count,metadata_end=f.tell(),metadata=selected,note='Read-only metadata inspection; no tensors loaded or inference executed')

if __name__=='__main__':
    result=inspect()
    destination=ROOT/'artifacts/v1_5-gguf-metadata.json'
    destination.parent.mkdir(exist_ok=True)
    destination.write_text(json.dumps(result,indent=2),encoding='utf-8')
    print(json.dumps(result,indent=2))
