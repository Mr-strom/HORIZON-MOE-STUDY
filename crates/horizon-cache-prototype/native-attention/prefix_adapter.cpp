// V1.9.5B fixed ten-region, in-memory adapter. No network or file/model loader.
// Preserve and reuse the corrected A allocation/synchronization implementation.
#define main hzn195a_preserved_main
#include "attention.cpp"
#undef main
#include "native-router-prefix.h"
#include <bcrypt.h>
#include <fcntl.h>
#include <io.h>
#include <functional>

namespace {
constexpr size_t SOURCE_BYTES=11076736,BPLAN=94638592;
struct Spec {const char*name;ggml_type type;int rows;size_t bytes;uint64_t start;};
const std::array<Spec,10>specs={{
 {"blk.0.attn_norm.weight",GGML_TYPE_F32,1,8192,146618912},
 {"blk.0.attn_q.weight",GGML_TYPE_Q4_K,D,2359296,148986400},
 {"blk.0.attn_k.weight",GGML_TYPE_Q4_K,D,2359296,144251424},
 {"blk.0.attn_v.weight",GGML_TYPE_Q6_K,D,3440640,151353888},
 {"blk.0.attn_q_norm.weight",GGML_TYPE_F32,1,8192,151345696},
 {"blk.0.attn_k_norm.weight",GGML_TYPE_F32,1,8192,146610720},
 {"blk.0.attn_output.weight",GGML_TYPE_Q4_K,D,2359296,146627104},
 {"blk.0.ffn_norm.weight",GGML_TYPE_F32,1,8192,340916768},
 {"blk.0.ffn_gate_inp.weight",GGML_TYPE_F32,64,524288,340392480},
 {"token_embd.weight/token50279",GGML_TYPE_Q4_K,1,1152,144222624}}};
using Hash=std::array<unsigned char,32>;
Hash sha(const void*p,size_t n){check(n<=SOURCE_BYTES,"hash input bound");Hash out{};
 check(BCryptHash(BCRYPT_SHA256_ALG_HANDLE,nullptr,0,(PUCHAR)p,ULONG(n),out.data(),ULONG(out.size()))==0,"Windows SHA256");return out;}
std::string hex(const Hash&h){static const char*digit="0123456789abcdef";std::string s;for(auto b:h){s+=digit[b>>4];s+=digit[b&15];}return s;}
struct Region {std::vector<uint8_t>bytes;Hash digest{};};
using Bank=std::array<Region,10>;
void validate_region(size_t index,const Region&r){check(index<specs.size(),"fixed tensor identity");const auto&s=specs[index];
 check(r.bytes.size()==s.bytes&&s.start%32==0&&s.start+s.bytes<=4213512736ull,"fixed source range/length");
 check(ggml_row_size(s.type,D)*s.rows==s.bytes,"native block/shape/stride");
 check(sha(r.bytes.data(),r.bytes.size())==r.digest,"quarantine SHA mismatch");
 if(s.type==GGML_TYPE_F32){for(size_t at=0;at<s.bytes;at+=4){float f;std::memcpy(&f,r.bytes.data()+at,4);check(std::isfinite(f),"nonfinite F32 source");}}
 else {const size_t block=s.type==GGML_TYPE_Q4_K?144:210;check(ggml_blck_size(s.type)==256&&ggml_type_size(s.type)==block&&s.bytes%block==0,"quantized block geometry");
  for(size_t at=0;at<s.bytes;at+=block)for(int scale=0;scale<(s.type==GGML_TYPE_Q4_K?2:1);scale++){size_t off=s.type==GGML_TYPE_Q4_K?size_t(scale*2):208;ggml_fp16_t f;std::memcpy(&f,r.bytes.data()+at+off,2);check(std::isfinite(ggml_fp16_to_fp32(f)),"nonfinite quantized scale");}}
}
void validate(const Bank&b){size_t total=0;for(size_t i=0;i<b.size();i++){validate_region(i,b[i]);total+=b[i].bytes.size();}check(total==SOURCE_BYTES&&BPLAN<=CEILING,"source/component allowance");}
std::array<ggml_tensor*,8>attention_tensors(SyntheticModel&m){auto&l=m.layers[0];return {l.attn_norm,l.wq,l.wk,l.wv,l.attn_q_norm,l.attn_k_norm,l.wo,l.ffn_norm};}
Bank synthetic_bank(){Bank b;
 {SyntheticModel m;Weights w(m);auto ts=attention_tensors(m);for(size_t i=0;i<ts.size();i++){auto*t=ts[i];b[i].bytes.resize(ggml_nbytes(t));ggml_backend_tensor_get(t,b[i].bytes.data(),0,b[i].bytes.size());}
  b[9].bytes.resize(1152);ggml_backend_tensor_get(m.layers[0].wq,b[9].bytes.data(),0,1152);}
 b[8].bytes.resize(524288);for(int e=0;e<64;e++)for(int i=0;i<D;i++){float f=float(((i*11+e*17+3)%89)-44)/8192.f;std::memcpy(b[8].bytes.data()+(e*D+i)*4,&f,4);}
 for(auto&r:b)r.digest=sha(r.bytes.data(),r.bytes.size());validate(b);return b;
}
// Immutable native-owned backing. No source pointer or arbitrary descriptor is bound.
struct AcceptedWeights {
 ggml_context_ptr ctx;ggml_backend_buffer_ptr buffer;std::array<ggml_tensor*,10>tensors{};std::array<Hash,10>digests{};
 explicit AcceptedWeights(SyntheticModel&m,const Bank&b){validate(b);ctx.reset(ggml_init({MiB,nullptr,true}));check(bool(ctx),"fixed weight context");
  for(size_t i=0;i<10;i++){const auto&s=specs[i];tensors[i]=ggml_new_tensor_2d(ctx.get(),s.type,D,s.rows);auto*t=tensors[i];check(ggml_nbytes(t)==s.bytes&&t->ne[0]==D&&t->ne[1]==s.rows&&t->nb[0]==ggml_type_size(s.type)&&t->nb[1]==ggml_row_size(s.type,D)&&t->nb[2]==s.bytes&&t->nb[3]==s.bytes,"native tensor size/shape/stride");}
  buffer.reset(ggml_backend_alloc_ctx_tensors_from_buft(ctx.get(),ggml_backend_cpu_buffer_type()));check(bool(buffer),"accepted CPU weight buffer");
  check(ggml_backend_buffer_get_size(buffer.get())<=SOURCE_BYTES+4096,"native padding ceiling");ggml_backend_buffer_set_usage(buffer.get(),GGML_BACKEND_BUFFER_USAGE_WEIGHTS);
  for(size_t i=0;i<10;i++){auto*t=tensors[i];check(t->data&&reinterpret_cast<uintptr_t>(t->data)%16==0,"native destination alignment");ggml_backend_tensor_set(t,b[i].bytes.data(),0,b[i].bytes.size());digests[i]=b[i].digest;}
  auto&l=m.layers[0];l.attn_norm=tensors[0];l.wq=tensors[1];l.wk=tensors[2];l.wv=tensors[3];l.attn_q_norm=tensors[4];l.attn_k_norm=tensors[5];l.wo=tensors[6];l.ffn_norm=tensors[7];
 }
 void unchanged()const{for(size_t i=0;i<10;i++)check(sha(tensors[i]->data,specs[i].bytes)==digests[i],"native packed weights changed");}
};
Bank decode_bank(const std::function<void(void*,size_t)>&read_exact){char magic[8];read_exact(magic,8);check(std::memcmp(magic,"HZNPFXB1",8)==0,"fixed wire version");Bank b;
 for(uint32_t i=0;i<10;i++){uint32_t id=0,length=0;read_exact(&id,4);read_exact(&length,4);check(id==i&&length==specs[i].bytes,"wire identity/length before allocation");read_exact(b[i].digest.data(),32);b[i].bytes.resize(length);read_exact(b[i].bytes.data(),length);validate_region(i,b[i]);}
 validate(b);return b;
}
Bank read_bank(){check(_setmode(_fileno(stdin),_O_BINARY)!=-1,"binary stdin");auto b=decode_bank([](void*p,size_t n){check(std::fread(p,1,n,stdin)==n,"short fixed binary quarantine");});check(std::fgetc(stdin)==EOF,"trailing quarantine bytes");return b;}
Bank wire_roundtrip(const Bank&bank){std::vector<uint8_t>wire;wire.reserve(SOURCE_BYTES+408);auto append=[&](const void*p,size_t n){const auto*b=static_cast<const uint8_t*>(p);wire.insert(wire.end(),b,b+n);};append("HZNPFXB1",8);
 for(uint32_t i=0;i<10;i++){uint32_t n=uint32_t(specs[i].bytes);append(&i,4);append(&n,4);append(bank[i].digest.data(),32);append(bank[i].bytes.data(),n);}check(wire.size()==SOURCE_BYTES+408,"wire exact bound");
 auto parse=[&](){size_t at=0;auto b=decode_bank([&](void*p,size_t n){check(at<=wire.size()&&n<=wire.size()-at,"bounded memory reader");std::memcpy(p,wire.data()+at,n);at+=n;});check(at==wire.size(),"memory wire trailing bytes");return b;};
 wire[8]=1;bool rejected=false;try{parse();}catch(...){rejected=true;}wire[8]=0;check(rejected,"wire wrong tensor identity accepted");passed.push_back("wire_identity_rejected_before_allocation");
 auto b=parse();for(size_t i=0;i<10;i++)check(b[i].bytes==bank[i].bytes&&b[i].digest==bank[i].digest,"wire payload changed");passed.push_back("binary_quarantine_roundtrip");return b;
}
Capture embedding(AcceptedWeights&w){Engine e;Session s(e);auto*idx=ggml_new_tensor_1d(s.result.get_ctx(),GGML_TYPE_I32,1);auto*out=ggml_get_rows(s.result.get_ctx(),w.tensors[9],idx);ggml_set_output(out);ggml_build_forward_expand(s.result.get_gf(),out);s.allocate(s.result.get_gf());int32_t local=0;ggml_backend_tensor_set(idx,&local,0,4);e.compute(s.result.get_gf());auto c=capture(out);for(auto f:c.values)check(std::isfinite(f),"finite decoded embedding");return c;}
struct PrefixRun {Run prefix;std::array<int32_t,8>ids{};};
void router_capture(Session&s,NativeRouterPrefix&router,PrefixRun&r){for(int i=0;i<8;i++){int id=ggml_get_i32_1d(router.ids,i);check(id>=0&&id<64&&std::find(r.ids.begin(),r.ids.begin()+i,id)==r.ids.begin()+i,"original unique top8");r.ids[i]=id;}
 for(auto&v:s.stages)if(v.second->type==GGML_TYPE_F32)r.prefix.trace[v.first]=capture(v.second);}
PrefixRun prefix_run(SyntheticModel&m,AcceptedWeights&w,const Capture&input,bool staged,int abort_at=0){Engine e;e.abort_at=abort_at;auto kv=make_kv(m);Batch b(0,1);std::copy(input.values.begin(),input.values.end(),b.u.data->embd.begin());
 auto slots=kv->find_slot(b.u,false);check(!slots.empty(),"prefix KV slot");llama_kv_cache_context memory(kv.get(),{slots},{b.u});check(memory.apply(),"prefix KV apply");PrefixRun r;
 if(!staged){Session s(e);auto p=s.params(m,b,memory);llama_adapter_loras loras;llama_adapter_cvec cvec;p.loras=&loras;p.cvec=&cvec;
  auto*x=ggml_new_tensor_2d(s.result.get_ctx(),GGML_TYPE_F32,D,1);ggml_set_output(x);s.stages["input"]=x;NativePrefix prefix(m,p,x,false);ggml_set_output(prefix.mask);s.stages["mask"]=prefix.mask;NativeRouterPrefix router(p,prefix.output,w.tensors[8]);
  ggml_set_output(router.ids);s.allocate(s.result.get_gf());ggml_backend_tensor_set(x,b.u.embd,0,D*4);s.result.set_inputs(&b.u);e.compute(s.result.get_gf());s.state->complete=true;router_capture(s,router,r);
 }else{
  {Session s(e);r.prefix.trace=s.execute(m,b,memory,true);}
  Session s(e);auto p=s.params(m,b,memory);llama_adapter_loras loras;p.loras=&loras;
  auto*x=ggml_new_tensor_2d(s.result.get_ctx(),GGML_TYPE_F32,D,1);llm_graph_context context(p);auto*z=native_postnorm(context,m,x);ggml_set_output(z);s.stages["ffn_norm"]=z;NativeRouterPrefix router(p,z,w.tensors[8]);ggml_set_output(router.ids);s.allocate(s.result.get_gf());
  const auto&residual=r.prefix.trace.at("ffn_inp").values;ggml_backend_tensor_set(x,residual.data(),0,residual.size()*4);e.compute(s.result.get_gf());s.state->complete=true;router_capture(s,router,r);
 }
 for(auto&v:kv->memory_breakdown())r.prefix.kv_bytes+=v.second;check(r.prefix.kv_bytes==2*MiB,"fixed actual KV allocation");
 ggml_context_ptr view{ggml_init({65536,nullptr,true})};auto*k=memory.get_k(view.get(),0);auto*v=memory.get_v(view.get(),0);
 const auto&cells=kv->get_cells(0);check(cells.seq_has(0,0)&&cells.pos_get(0)==0,"position0 native KV identity");
 for(int h=0;h<H;h++)for(int i=0;i<HD;i++){r.prefix.kv.push_back(ggml_get_f32_nd(k,i,h,0,0));r.prefix.kv.push_back(ggml_get_f32_nd(v,0,h,i,0));}kv_conversion(r.prefix,0);return r;
}
void print_capture(const Capture&c){std::printf("{\"dims\":[%lld,%lld,%lld,%lld],\"values\":[",(long long)c.dims[0],(long long)c.dims[1],(long long)c.dims[2],(long long)c.dims[3]);for(size_t i=0;i<c.values.size();i++){if(i)std::printf(",");float f=c.values[i];if(std::isinf(f))std::printf("null");else if(f==0&&std::signbit(f))std::printf("-0.0");else std::printf("%.9g",f);}std::printf("]}");}
}
int main(int argc,char**argv){AddVectoredExceptionHandler(1,crash);try{
 check(BPLAN<=CEILING&&ggml_tensor_overhead()==368,"B component and native ABI");
 check(argc==2,"one fixed mode only");std::string mode=argv[1];if(mode=="--plan"){std::printf("{\"component_plan\":%zu,\"ceiling\":%zu,\"body_bytes\":%zu,\"network_enabled\":false}\n",BPLAN,CEILING,SOURCE_BYTES);return 0;}
 bool synthetic=mode=="--synthetic-adapter";check(synthetic||mode=="--quarantine-prefix","fixed adapter mode");MEMORYSTATUSEX mem{};mem.dwLength=sizeof(mem);check(GlobalMemoryStatusEx(&mem)&&mem.ullAvailPhys>=3ull*1024*MiB,"available RAM below3GiB");
 Bank bank=synthetic?synthetic_bank():read_bank();if(synthetic)bank=wire_roundtrip(bank);
 if(synthetic){bool rejected=false;bank[1].bytes[17]^=1;try{validate(bank);}catch(...){rejected=true;}bank[1].bytes[17]^=1;check(rejected,"corrupt hash accepted");passed.push_back("corrupt_source_rejected");
  auto saved=bank[0].bytes;bank[0].bytes.pop_back();rejected=false;try{validate(bank);}catch(...){rejected=true;}bank[0].bytes=std::move(saved);check(rejected,"wrong source length accepted");passed.push_back("wrong_length_rejected");
  float bad=INFINITY;std::array<uint8_t,4>old;std::copy_n(bank[8].bytes.data(),4,old.data());std::memcpy(bank[8].bytes.data(),&bad,4);auto hash=bank[8].digest;bank[8].digest=sha(bank[8].bytes.data(),bank[8].bytes.size());rejected=false;try{validate(bank);}catch(...){rejected=true;}std::copy(old.begin(),old.end(),bank[8].bytes.begin());bank[8].digest=hash;check(rejected,"nonfinite router accepted");passed.push_back("nonfinite_F32_rejected");
  for(size_t i:{size_t(1),size_t(3)}){size_t off=i==1?0:208;std::array<uint8_t,2>saved;std::copy_n(bank[i].bytes.data()+off,2,saved.data());bank[i].bytes[off]=0;bank[i].bytes[off+1]=0x7c;auto digest=bank[i].digest;bank[i].digest=sha(bank[i].bytes.data(),bank[i].bytes.size());rejected=false;try{validate(bank);}catch(...){rejected=true;}std::copy(saved.begin(),saved.end(),bank[i].bytes.begin()+off);bank[i].digest=digest;check(rejected,"nonfinite quantized scale accepted");}passed.push_back("Q4K_Q6K_nonfinite_scales_rejected");}
 SyntheticModel m;AcceptedWeights weights(m,bank);auto input=embedding(weights);auto start=std::chrono::steady_clock::now();auto reference=prefix_run(m,weights,input,false);auto mid=std::chrono::steady_clock::now();auto candidate=prefix_run(m,weights,input,true);auto end=std::chrono::steady_clock::now();compare(reference.prefix,candidate.prefix);check(reference.ids==candidate.ids,"router ID/order divergence");passed.push_back("resident_staged_attention_router_bit_exact");passed.push_back("original_top8_order_and_weights_preserved");passed.push_back("native_embedding_and_F16_KV");
 if(synthetic){for(int abort_at:{1,3}){bool rejected=false;try{prefix_run(m,weights,input,true,abort_at);}catch(...){rejected=true;}check(rejected&&live_engines==0&&live_sessions==0,"adapter abort/completion teardown");}passed.push_back("adapter_native_abort_and_cleanup");
  {Engine e;e.cancelled=true;bool rejected=false;try{e.compute(nullptr);}catch(...){rejected=true;}check(rejected&&e.calls==0,"pre-entry cancel");}passed.push_back("adapter_preentry_cancel");
  auto recovered=prefix_run(m,weights,input,true);compare(reference.prefix,recovered.prefix);check(reference.ids==recovered.ids,"adapter recovery route");passed.push_back("fresh_KV_recovery");}
 validate(bank);weights.unchanged();check(live_engines==0&&live_sessions==0,"adapter final ownership counters");passed.push_back("all_packed_bytes_preserved");passed.push_back("native_teardown");
 PROCESS_MEMORY_COUNTERS_EX pm{};pm.cb=sizeof(pm);check(GetProcessMemoryInfo(GetCurrentProcess(),(PROCESS_MEMORY_COUNTERS*)&pm,sizeof(pm)),"process sample");
 std::printf("{\"synthetic_weights\":%s,\"network_requests\":0,\"component_plan\":%zu,\"ceiling\":%zu,\"source_bytes\":%zu,\"native_weight_bytes\":%zu,\"metadata_used\":%zu,\"scheduler_peak\":%zu,\"context_used_peak\":%zu,\"graph_nodes_max\":%d,\"kv_bytes\":%zu,\"stage_comparisons\":%zu,\"finite_values\":%zu,\"mask_infinities\":%zu,\"max_abs\":%.17g,\"max_relative\":%.17g,\"rmse\":%.17g,\"reference_ns\":%lld,\"candidate_ns\":%lld,\"private_sample\":%zu,\"peak_commit_counter\":%zu,\"working_set_sample\":%zu,\"peak_working_set\":%zu,\"live_engines\":%d,\"live_sessions\":%d,\"expert_ffns_executed\":0,\"expert_ids\":[",synthetic?"true":"false",BPLAN,CEILING,SOURCE_BYTES,ggml_backend_buffer_get_size(weights.buffer.get()),ggml_used_mem(weights.ctx.get()),max_backend,max_context,max_nodes,reference.prefix.kv_bytes,stages_compared,compared,special_values,maximum,primary_relative,std::sqrt(primary_squares/std::max<size_t>(1,compared)),std::chrono::duration_cast<std::chrono::nanoseconds>(mid-start).count(),std::chrono::duration_cast<std::chrono::nanoseconds>(end-mid).count(),pm.PrivateUsage,pm.PeakPagefileUsage,pm.WorkingSetSize,pm.PeakWorkingSetSize,live_engines.load(),live_sessions.load());
 for(int i=0;i<8;i++)std::printf("%s%d",i?",":"",reference.ids[i]);std::printf("],\"gate_weight_bits\":[");auto&g=reference.prefix.trace.at("ffn_moe_weights").values;for(int i=0;i<8;i++){uint32_t u;std::memcpy(&u,&g[i],4);std::printf("%s%u",i?",":"",u);}std::printf("],\"source_sha256\":[");for(size_t i=0;i<10;i++)std::printf("%s\"%s\"",i?",":"",hex(bank[i].digest).c_str());std::printf("],\"checks\":[");for(size_t i=0;i<passed.size();i++)std::printf("%s\"%s\"",i?",":"",passed[i].c_str());std::printf("],\"reference_stages\":{");size_t stage=0;for(auto&v:reference.prefix.trace){std::printf("%s\"%s\":",stage++?",":"",v.first.c_str());print_capture(v.second);}std::printf("}}\n");return 0;
 }catch(const std::exception&e){std::fprintf(stderr,"fixed prefix adapter: %s\n",e.what());return 1;}}
