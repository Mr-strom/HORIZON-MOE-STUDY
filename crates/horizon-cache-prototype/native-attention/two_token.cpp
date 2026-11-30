// Isolated V1.9.5D: exact preserved native prefix/KV helpers, synthetic weights only.
#include "prefix-library.h"

namespace {
constexpr size_t DPLAN=320*MiB,DCEILING=384*MiB;
using Clock=std::chrono::steady_clock;
bool synthetic_mode=true;
uint64_t elapsed(Clock::time_point t){return std::chrono::duration_cast<std::chrono::nanoseconds>(Clock::now()-t).count();}
void print_capture_d(const Capture&c){std::printf("{\"dims\":[%lld,%lld,%lld,%lld],\"values\":[",(long long)c.dims[0],(long long)c.dims[1],(long long)c.dims[2],(long long)c.dims[3]);for(size_t i=0;i<c.values.size();i++){if(i)std::printf(",");float f=c.values[i];if(std::isinf(f))std::printf("null");else if(f==0&&std::signbit(f))std::printf("-0.0");else std::printf("%.9g",f);}std::printf("]}");}
void print_snapshot(const Snapshot&s){std::printf("{");size_t at=0;for(auto&v:s){std::printf("%s\"%s\":",at++?",":"",v.first.c_str());print_capture_d(v.second);}std::printf("}");}
struct Router {
 ggml_context_ptr context;ggml_tensor*t=nullptr;
 Router(const Bank&b){context.reset(ggml_init({MiB,nullptr,false}));check(bool(context),"router arena");t=ggml_new_tensor_2d(context.get(),GGML_TYPE_F32,D,64);std::memcpy(t->data,b[8].bytes.data(),524288);}
};
struct Route {Snapshot trace;std::array<int32_t,8>ids{};};
Route route(SyntheticModel&m,Router&w,const Capture&input){
 check(input.dims[0]==D&&input.dims[1]==1&&input.values.size()==D,"one-token router handoff");Engine e;Session s(e);llm_graph_params p{};llama_adapter_loras loras;p.arch=LLM_ARCH_OLMOE;p.hparams=m.hparams;p.hparams.n_expert_groups=1;p.ubatch.n_tokens=1;p.n_outputs=1;p.res=&s.result;p.backend_cpu=e.cpu;p.sched=e.sched;p.loras=&loras;
 p.cb=[&](const llama_ubatch&,ggml_tensor*t,const char*n,int){ggml_set_output(t);s.stages[n]=t;};
 auto*x=ggml_new_tensor_2d(s.result.get_ctx(),GGML_TYPE_F32,D,1);NativeRouterPrefix router(p,x,w.t);ggml_set_output(router.ids);s.allocate(s.result.get_gf());ggml_backend_tensor_set(x,input.values.data(),0,D*4);e.compute(s.result.get_gf());s.state->complete=true;
 Route r;for(int i=0;i<8;i++){r.ids[i]=ggml_get_i32_1d(router.ids,i);check(r.ids[i]>=0&&r.ids[i]<64&&std::find(r.ids.begin(),r.ids.begin()+i,r.ids[i])==r.ids.begin()+i,"unique native top8");}for(auto&v:s.stages)if(v.second->type==GGML_TYPE_F32)r.trace[v.first]=capture(v.second);return r;
}
// Each synthetic embedding is an explicit native get_rows of a deterministic Q4_K row.
struct Rows {ggml_context_ptr context;ggml_backend_buffer_ptr buffer;ggml_tensor*t=nullptr;
 Rows(const Bank&b,const Region&second){context.reset(ggml_init({65536,nullptr,true}));check(bool(context),"row metadata");t=ggml_new_tensor_2d(context.get(),GGML_TYPE_Q4_K,D,2);buffer.reset(ggml_backend_alloc_ctx_tensors_from_buft(context.get(),ggml_backend_cpu_buffer_type()));check(bool(buffer)&&ggml_nbytes(t)==2304,"two-row geometry");ggml_backend_tensor_set(t,b[9].bytes.data(),0,1152);ggml_backend_tensor_set(t,second.bytes.data(),1152,1152);}
};
Capture embedding_d(Rows&w,int token){check(token==0||token==1,"embedding identity");Engine e;Session s(e);auto*idx=ggml_new_tensor_1d(s.result.get_ctx(),GGML_TYPE_I32,1);auto*y=ggml_get_rows(s.result.get_ctx(),w.t,idx);ggml_set_output(y);ggml_build_forward_expand(s.result.get_gf(),y);s.allocate(s.result.get_gf());int32_t slot=token;ggml_backend_tensor_set(idx,&slot,0,4);e.compute(s.result.get_gf());return capture(y);}
void check_second(const Region&r){check(r.bytes.size()==1152&&sha(r.bytes.data(),r.bytes.size())==r.digest,"second row length/hash");Region test=r;validate_region(9,test);}
std::pair<Bank,Region>decode_two(const std::function<void(void*,size_t)>&read){char magic[8];read(magic,8);check(std::memcmp(magic,"HZNTWOD1",8)==0,"two-row wire version");
 // Existing ten-region parser validates identities, exact sizes, blocks and hashes.
 std::array<uint8_t,8>inner{};read(inner.data(),8);check(std::memcmp(inner.data(),"HZNPFXB1",8)==0,"inner version");size_t prefix=0;auto bank=decode_bank([&](void*p,size_t n){if(prefix<8){check(prefix==0&&n==8,"parser prefix");std::memcpy(p,inner.data(),8);prefix=8;}else read(p,n);});
 uint32_t id=0,len=0;read(&id,4);read(&len,4);check(id==10&&len==1152,"second row identity/length before allocation");Region row;read(row.digest.data(),32);row.bytes.resize(len);read(row.bytes.data(),len);check_second(row);return {std::move(bank),std::move(row)};
}
std::pair<Bank,Region>read_two(){check(_setmode(_fileno(stdin),_O_BINARY)!=-1,"binary input");return decode_two([](void*p,size_t n){check(std::fread(p,1,n,stdin)==n,"short bounded two-row wire");});}
void wire_checks(Bank&bank,Region&second){std::vector<uint8_t>wire;wire.reserve(11078344);auto append=[&](const void*p,size_t n){const auto*b=(const uint8_t*)p;wire.insert(wire.end(),b,b+n);};append("HZNTWOD1HZNPFXB1",16);for(uint32_t i=0;i<11;i++){const auto&r=i<10?bank[i]:second;uint32_t len=uint32_t(r.bytes.size());append(&i,4);append(&len,4);append(r.digest.data(),32);append(r.bytes.data(),len);}check(wire.size()==11078344,"two-row framing bound");
 auto parse=[&](size_t bound){size_t at=0;auto b=decode_two([&](void*p,size_t n){check(at<=bound&&n<=bound-at,"truncated synthetic wire");std::memcpy(p,wire.data()+at,n);at+=n;});check(at==bound,"trailing synthetic wire");return b;};
 auto accepted=parse(wire.size());for(int i=0;i<10;i++)check(accepted.first[i].bytes==bank[i].bytes,"source changed in two-row wire");check(accepted.second.bytes==second.bytes,"second row changed in wire");
 wire[16]=1;bool rejected=false;try{parse(wire.size());}catch(...){rejected=true;}wire[16]=0;check(rejected,"wrong initial tensor identity");
 wire.back()^=1;rejected=false;try{parse(wire.size());}catch(...){rejected=true;}wire.back()^=1;check(rejected,"corrupt second embedding accepted");
 rejected=false;try{parse(wire.size()-1);}catch(...){rejected=true;}check(rejected,"truncated second embedding accepted");
}
Run slice_prefill(const Run&pf,int token){Run out;out.kv=pf.kv;out.kv_bytes=pf.kv_bytes;for(auto&entry:pf.trace){const auto&full=entry.second;Capture one;one.dims=full.dims;int axis=(entry.first=="Qcur_rope"||entry.first=="Kcur_rope"||entry.first=="Vcur")?2:1;check(full.dims[axis]==2,"prefill token axis");one.dims[axis]=1;size_t size=1;for(auto d:one.dims)size*=size_t(d);one.values.resize(size);for(size_t i=0;i<size;i++){size_t n=i,idx=0,stride=1;for(int d=0;d<4;d++){size_t v=n%one.dims[d];n/=one.dims[d];if(d==axis)v=token;idx+=v*stride;stride*=full.dims[d];}one.values[i]=full.values.at(idx);}out.trace[entry.first]=std::move(one);}return out;}
void emit(int token,const Run&ref,const Run&candidate,const Route&r,const Route&c,uint64_t ref_ns,uint64_t cand_ns){
 compare(ref,candidate);check(r.ids==c.ids,"native original route mismatch");Run a,b;a.trace=r.trace;b.trace=c.trace;compare(a,b);
 std::printf("{\"kind\":\"token\",\"synthetic_weights\":%s,\"token_index\":%d,\"token_id_plan\":%d,\"position\":%d,\"layer\":0,\"ids\":[",synthetic_mode?"true":"false",token,50279+token,token);for(int i=0;i<8;i++)std::printf("%s%d",i?",":"",r.ids[i]);std::printf("],\"gate_bits\":[");const auto&g=r.trace.at("ffn_moe_weights").values;for(int i=0;i<8;i++){uint32_t u;std::memcpy(&u,&g[i],4);std::printf("%s%u",i?",":"",u);}std::printf("],\"reference_ns\":%llu,\"candidate_ns\":%llu,\"reference\":",(unsigned long long)ref_ns,(unsigned long long)cand_ns);print_snapshot(ref.trace);std::printf(",\"router\":");print_snapshot(r.trace);std::printf(",\"kv\":[");for(size_t i=0;i<ref.kv.size();i++)std::printf("%s%.9g",i?",":"",ref.kv[i]);std::printf("],\"kv_bytes\":%zu}\n",ref.kv_bytes);std::fflush(stdout);
}
void ack(int token){char line[32]{};check(std::fgets(line,sizeof(line),stdin),"parent completion acknowledgement");const std::string expected="DONE "+std::to_string(token)+"\n";check(line==expected,"invalid/premature continuation acknowledgement");}
}
int main(int argc,char**argv){try{
 check(argc==2,"one mode");std::string mode=argv[1];bool synthetic=mode=="--synthetic-two-token"||mode=="--synthetic-quarantine-two-token";check(synthetic||mode=="--quarantine-two-token","fixed target mode");check(DPLAN<=DCEILING,"D component bound");MEMORYSTATUSEX mem{};mem.dwLength=sizeof(mem);check(GlobalMemoryStatusEx(&mem)&&mem.ullAvailPhys>=3ull*1024*MiB,"available RAM below3GiB");
 synthetic_mode=synthetic;Bank bank;Region second;if(mode=="--synthetic-two-token"){bank=synthetic_bank();second.bytes.assign(bank[1].bytes.begin()+1152,bank[1].bytes.begin()+2304);second.digest=sha(second.bytes.data(),second.bytes.size());wire_checks(bank,second);}else{auto accepted=read_two();bank=std::move(accepted.first);second=std::move(accepted.second);}check_second(second);
 SyntheticModel m;AcceptedWeights weights(m,bank);Rows rows(bank,second);Router router(bank);auto digest=weight_digest(m);Capture embeddings[2]={embedding_d(rows,0),embedding_d(rows,1)};Run reference[2],candidate[2];
 {Engine er,ec;auto kr=make_kv(m),kc=make_kv(m);for(int token=0;token<2;token++){
  Batch br(token,1),bc(token,1);std::copy(embeddings[token].values.begin(),embeddings[token].values.end(),br.u.data->embd.begin());std::copy(embeddings[token].values.begin(),embeddings[token].values.end(),bc.u.data->embd.begin());auto t=Clock::now();reference[token]=evaluate(m,er,*kr,br,false);auto rr=route(m,router,reference[token].trace.at("ffn_norm"));auto rt=elapsed(t);t=Clock::now();candidate[token]=evaluate(m,ec,*kc,bc,true);auto cr=route(m,router,candidate[token].trace.at("ffn_norm"));auto ct=elapsed(t);mask_and_rotation(reference[token],token);kv_conversion(reference[token],token);emit(token,reference[token],candidate[token],rr,cr,rt,ct);ack(token);
 }}
 check(reference[0].kv.size()*2==reference[1].kv.size()&&std::memcmp(reference[0].kv.data(),reference[1].kv.data(),reference[0].kv.size()*4)==0,"prior KV overwritten");
 {Engine e;auto kv=make_kv(m);Batch b(0,2);for(int token=0;token<2;token++)std::copy(embeddings[token].values.begin(),embeddings[token].values.end(),b.u.data->embd.begin()+token*D);auto pf=evaluate(m,e,*kv,b,false);for(int token=0;token<2;token++){prefill_compare(reference[token],pf,token);auto s=slice_prefill(pf,token);auto r=route(m,router,s.trace.at("ffn_norm"));std::printf("{\"kind\":\"prefill\",\"token_index\":%d,\"ids\":[",token);for(int i=0;i<8;i++)std::printf("%s%d",i?",":"",r.ids[i]);std::printf("],\"reference\":");print_snapshot(s.trace);std::printf(",\"router\":");print_snapshot(r.trace);std::printf("}\n");std::fflush(stdout);}check(reference[1].kv==pf.kv,"prefill KV mismatch");}
 for(int abort_at:{1,3}){Engine e;auto kv=make_kv(m);Batch b(0,1);e.abort_at=abort_at;bool rejected=false;try{evaluate(m,e,*kv,b,true);}catch(...){rejected=true;}check(rejected&&!e.active&&e.release_guard_seen,"native cancellation/fence");}
 {Engine e;auto kv=make_kv(m);Batch b(0,1);std::copy(embeddings[0].values.begin(),embeddings[0].values.end(),b.u.data->embd.begin());auto recovered=evaluate(m,e,*kv,b,true);compare(reference[0],recovered);}
 weights.unchanged();validate(bank);check_second(second);check(weight_digest(m)==digest&&live_engines==0&&live_sessions==0,"unchanged weights/teardown");PROCESS_MEMORY_COUNTERS_EX pm{};pm.cb=sizeof(pm);check(GetProcessMemoryInfo(GetCurrentProcess(),(PROCESS_MEMORY_COUNTERS*)&pm,sizeof(pm)),"process diagnostics");
 std::printf("{\"kind\":\"summary\",\"stage_comparisons\":%zu,\"finite_values\":%zu,\"prefill_values\":%zu,\"prefill_exact\":%s,\"prefill_max_absolute\":%.17g,\"max_absolute\":%.17g,\"kv_bytes\":2097152,\"scheduler_peak\":%zu,\"context_used_peak\":%zu,\"weight_backing\":%zu,\"router_arena\":1048576,\"peak_working_set\":%zu,\"private_sample\":%zu,\"position1_rotation_delta\":%.17g,\"minimum_prior_probability\":%.17g,\"live_engines\":%d,\"live_sessions\":%d,\"component_plan\":%zu,\"ceiling\":%zu,\"cancel_recovery\":true}\n",stages_compared,compared,prefill_values,prefill_exact?"true":"false",prefill_max,maximum,max_backend,max_context,ggml_backend_buffer_get_size(weights.buffer.get()),pm.PeakWorkingSetSize,pm.PrivateUsage,position1_delta,minimum_prior_probability,live_engines.load(),live_sessions.load(),DPLAN,DCEILING);return 0;
 }catch(const std::exception&e){std::fprintf(stderr,"two-token native: %s\n",e.what());return 1;}}
