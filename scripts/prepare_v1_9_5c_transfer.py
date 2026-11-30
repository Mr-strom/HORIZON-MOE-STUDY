"""Create fixed larger transfer from the tested ten-range implementation, preserving it."""
from plan_v1_9_5c_layer import ROOT,OUT

def main():
    s=(ROOT/'scripts/prefix_v1_9_5b_transfer.py').read_text()
    s=s.replace('Prepared Gate A transport','Prepared Gate B transport').replace('Live network driver disabled: Gate A has not been approved','Live network driver must come from the approval-bound Gate B runner')
    s=s.replace('from prefix_v1_9_5b_plan import preflight, BODY_BYTES','from plan_v1_9_5c_layer import preflight, BODY_CAP as BODY_BYTES')
    s=s.replace('memory,factory=None','memory,prefix_check,factory=None').replace('self.deadline=time.monotonic()+120','self.prefix_check=prefix_check;self.prefix_verified=False\n        self.deadline=time.monotonic()+300').replace('self.requests>40','self.requests>136')
    s=s.replace("s=self.ranges[index];n=s['bytes'];rid=f'prefix-{index}'", "if index>=10 and not self.prefix_verified:raise RuntimeError('Fresh prefix guard required before expert request')\n        s=self.ranges[index];n=s['bytes'];rid=f'layer-{index}'")
    s=s.replace("validate_response(r.status,dict(r.getheaders()),s['start'],n)","validate_response(r.status,dict(r.getheaders()),s['start'],n)\n                    if r.getheader('Transfer-Encoding')is not None:raise RuntimeError('Transfer-Encoding unsupported; no body consumed')")
    s=s.replace("hashes.append(self.fetch_one(i,q,offset));offset+=s['bytes']", "hashes.append(self.fetch_one(i,q,offset));offset+=s['bytes']\n            if i==9:\n                self.prefix_check(memoryview(q)[:offset],hashes);self.check();self.prefix_verified=True")
    (OUT/'layer_transfer.py').write_text(s)
    print('Prepared fixed34range/300s/136request class; no live driver invoked')

if __name__=='__main__':main()
