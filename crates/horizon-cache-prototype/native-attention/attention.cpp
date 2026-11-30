// Isolated V1.9.5A synthetic native attention/KV fixture. No model file API.
#include "native-prefix.h"
#include "llama-cparams.h"
#include "llama-kv-cache.h"
#include "ggml-cpu.h"
#include "ggml-backend.h"
#include <algorithm>
#include <array>
#include <atomic>
#include <chrono>
#include <cstdio>
#include <cstring>
#include <map>
#include <numeric>
#include <stdexcept>
#include <string>
#include <vector>
#include <windows.h>
#include <psapi.h>

namespace {
constexpr int D=2048,H=16,HD=128,CAPACITY=256,NODES=128;
constexpr size_t MiB=1048576,CEILING=96*MiB,PLAN=80*MiB;
const char*phase="start";
std::atomic<int>live_engines{0},live_sessions{0};size_t max_backend=0,max_context=0;int max_nodes=0;
double prefill_max=0,prefill_relative=0,prefill_squares=0;size_t prefill_values=0;bool prefill_exact=true;
double primary_relative=0,primary_squares=0,position1_delta=0,minimum_prior_probability=1;
size_t special_values=0;
std::vector<std::string>passed;
LONG CALLBACK crash(EXCEPTION_POINTERS*p){if(p->ExceptionRecord->ExceptionCode!=EXCEPTION_ACCESS_VIOLATION)return EXCEPTION_CONTINUE_SEARCH;HMODULE m=nullptr;GetModuleHandleExW(GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS|GET_MODULE_HANDLE_EX_FLAG_UNCHANGED_REFCOUNT,reinterpret_cast<LPCWSTR>(p->ExceptionRecord->ExceptionAddress),&m);wchar_t name[MAX_PATH]{};GetModuleFileNameW(m,name,MAX_PATH);std::fprintf(stderr,"owned native fault phase=%s code=%lx module=%ls rva=%llx\n",phase,p->ExceptionRecord->ExceptionCode,name,static_cast<unsigned long long>(reinterpret_cast<uintptr_t>(p->ExceptionRecord->ExceptionAddress)-reinterpret_cast<uintptr_t>(m)));return EXCEPTION_CONTINUE_SEARCH;}
void check(bool ok,const char*why){if(!ok)throw std::runtime_error(why);}
struct SyntheticModel final:llama_model {
 SyntheticModel():llama_model(llama_model_params{}) {
  arch=LLM_ARCH_OLMOE;hparams.n_layer_all=16;hparams.n_embd=D;hparams.n_ctx_train=4096;
  hparams.n_head_arr.fill(H);hparams.n_head_kv_arr.fill(H);hparams.n_ff_arr.fill(1024);
  hparams.n_embd_head_k_full=HD;hparams.n_embd_head_v_full=HD;hparams.n_rot_full=HD;
  hparams.rope_type=LLAMA_ROPE_TYPE_NEOX;hparams.f_norm_rms_eps=1e-5f;
  std::iota(hparams.kv_source_impl.begin(),hparams.kv_source_impl.end(),0);hparams.rope_pattern.fill(1);
  hparams.n_expert=64;hparams.n_expert_used_arr.fill(8);layers.resize(16);
 }
 // No loader can be called in this synthetic model; native base lifetime is real.
 void load_stats(llama_model_loader&)override{throw std::runtime_error("loader forbidden");}
 void load_hparams(llama_model_loader&)override{throw std::runtime_error("loader forbidden");}
 void load_vocab(llama_model_loader&)override{throw std::runtime_error("loader forbidden");}
 bool load_tensors(llama_model_loader&)override{throw std::runtime_error("loader forbidden");}
 void load_arch_hparams(llama_model_loader&)override{throw std::runtime_error("loader forbidden");}
 void load_arch_tensors(llama_model_loader&)override{throw std::runtime_error("loader forbidden");}
 std::unique_ptr<llm_graph_context>build_arch_graph(const llm_graph_params&)const override{throw std::runtime_error("whole model forbidden");}
};
struct Weights {
 ggml_context_ptr context;ggml_backend_buffer_ptr buffer;size_t used=0;
 explicit Weights(SyntheticModel&m){
  check(PLAN<=CEILING,"component ceiling");ggml_init_params init{MiB,nullptr,true};context.reset(ggml_init(init));check(bool(context),"weight metadata");
  auto&l=m.layers[0];
  l.wq=ggml_new_tensor_2d(context.get(),GGML_TYPE_Q4_K,D,D);l.wk=ggml_new_tensor_2d(context.get(),GGML_TYPE_Q4_K,D,D);
  l.wv=ggml_new_tensor_2d(context.get(),GGML_TYPE_Q6_K,D,D);l.wo=ggml_new_tensor_2d(context.get(),GGML_TYPE_Q4_K,D,D);
  l.attn_norm=ggml_new_tensor_1d(context.get(),GGML_TYPE_F32,D);l.attn_q_norm=ggml_new_tensor_1d(context.get(),GGML_TYPE_F32,D);
  l.attn_k_norm=ggml_new_tensor_1d(context.get(),GGML_TYPE_F32,D);l.ffn_norm=ggml_new_tensor_1d(context.get(),GGML_TYPE_F32,D);
  buffer.reset(ggml_backend_alloc_ctx_tensors_from_buft(context.get(),ggml_backend_cpu_buffer_type()));check(bool(buffer),"native weight backing");
  ggml_backend_buffer_set_usage(buffer.get(),GGML_BACKEND_BUFFER_USAGE_WEIGHTS);
  check(ggml_backend_buffer_get_size(buffer.get())+MiB<=16*MiB,"weight component bound");
  std::array<ggml_tensor*,4>matrices={l.wq,l.wk,l.wv,l.wo};std::array<float,D>row{};
  for(int salt=1;salt<=4;salt++){auto*t=matrices[salt-1];for(int j=0;j<D;j++){for(int i=0;i<D;i++)row[i]=float(((i*13+j*7+salt*19)%97)-48)/4096.f;
    check(ggml_quantize_chunk(t->type,row.data(),static_cast<char*>(t->data)+j*t->nb[1],0,1,D,nullptr)==t->nb[1],"native row quantization");}}
  std::array<ggml_tensor*,4>norms={l.attn_norm,l.attn_q_norm,l.attn_k_norm,l.ffn_norm};
  for(int salt=1;salt<=4;salt++)for(int i=0;i<D;i++)ggml_set_f32_1d(norms[salt-1],i,1.f+float((i+salt)%11-5)/128.f);
  used=ggml_used_mem(context.get());
 }
};
struct Batch {
 llama_ubatch u{};
 Batch(int start,int n){check(start>=0&&start+n<=2&&n>0,"position boundary");u.data=std::make_shared<llama_ubatch::data_t>();auto&d=*u.data;
  d.embd.resize(D*n);d.pos.resize(n);d.n_seq_id.assign(n,1);d.seq_id_data.assign(n,0);d.seq_id.resize(n);d.seq_id_unq={0};d.seq_idx.assign(LLAMA_MAX_SEQ,-1);d.seq_idx[0]=0;d.output.assign(n,1);
  for(int j=0;j<n;j++){d.pos[j]=start+j;d.seq_id[j]=d.seq_id_data.data()+j;for(int i=0;i<D;i++)d.embd[j*D+i]=float(((37*i+11+(start+j)*29)%127)-63)/64.f;}
  u.b_equal_seqs=1;u.n_tokens=n;u.n_seq_tokens=n;u.n_seqs=u.n_seqs_unq=u.n_pos=1;u.embd=d.embd.data();u.pos=d.pos.data();u.n_seq_id=d.n_seq_id.data();u.seq_id=d.seq_id.data();u.seq_id_unq=d.seq_id_unq.data();u.seq_idx=d.seq_idx.data();u.output=d.output.data();
 }
};
struct Engine {
 ggml_backend_t cpu=nullptr;ggml_backend_sched_t sched=nullptr;int calls=0,abort_at=0,aborts=0;bool active=false,release_guard_seen=false,cancelled=false;
 static bool abort(void*p){auto&e=*static_cast<Engine*>(p);++e.aborts;e.release_guard_seen=e.active;return e.cancelled||(e.abort_at&&e.aborts>=e.abort_at);}
 Engine(){cpu=ggml_backend_cpu_init();check(cpu,"CPU backend");ggml_backend_cpu_set_n_threads(cpu,1);ggml_backend_cpu_set_abort_callback(cpu,abort,this);
  sched=ggml_backend_sched_new(&cpu,nullptr,1,NODES,false,false);if(!sched){ggml_backend_free(cpu);cpu=nullptr;throw std::runtime_error("CPU scheduler");}++live_engines;}
 void compute(ggml_cgraph*g){check(calls<16&&!active&&!cancelled,"replay/active/cancel guard");++calls;active=true;auto s=ggml_backend_sched_graph_compute(sched,g);ggml_backend_sched_synchronize(sched);active=false;check(s==GGML_STATUS_SUCCESS,"CPU evaluation cancelled/failed");}
 void reset(){check(!active,"premature graph release");ggml_backend_sched_synchronize(sched);ggml_backend_sched_reset(sched);}
 ~Engine(){if(sched){ggml_backend_sched_synchronize(sched);ggml_backend_sched_free(sched);}if(cpu){ggml_backend_cpu_set_abort_callback(cpu,nullptr,nullptr);ggml_backend_free(cpu);}--live_engines;}
};
struct Capture {std::array<int64_t,4>dims{};std::vector<float>values;};
using Snapshot=std::map<std::string,Capture>;
struct ViewState{bool live=true,complete=false;};
struct ViewTicket{std::weak_ptr<ViewState>owner;ggml_tensor*t=nullptr;};
Capture capture(ggml_tensor*t){check(t&&t->type==GGML_TYPE_F32&&ggml_nelements(t)<=32768,"capture type/size");Capture c;std::copy(t->ne,t->ne+4,c.dims.begin());c.values.reserve(ggml_nelements(t));
 for(int l=0;l<t->ne[3];l++)for(int k=0;k<t->ne[2];k++)for(int j=0;j<t->ne[1];j++)for(int i=0;i<t->ne[0];i++)c.values.push_back(ggml_get_f32_nd(t,i,j,k,l));return c;}
struct Session {
 Engine&e;llm_graph_result result{NODES};std::map<std::string,ggml_tensor*>stages;std::map<std::string,int>seen;
 std::shared_ptr<ViewState>state=std::make_shared<ViewState>();
 Session(Engine&en):e(en){++live_sessions;}
 ~Session(){state->live=false;state->complete=false;e.reset();--live_sessions;}
 ViewTicket ticket(const std::string&name){return {state,stages.at(name)};}
 static Capture read(const ViewTicket&t){auto s=t.owner.lock();check(s&&s->live&&s->complete,"stale/incomplete native view");return capture(t.t);}
 llm_graph_params params(SyntheticModel&m,const Batch&b,llama_kv_cache_context&memory){llm_graph_params p{};p.arch=LLM_ARCH_OLMOE;p.hparams=m.hparams;p.ubatch=b.u;p.n_outputs=b.u.n_tokens;p.res=&result;p.backend_cpu=e.cpu;p.sched=e.sched;p.mctx=&memory;
  p.cparams.n_ctx=p.cparams.n_ctx_seq=256;p.cparams.n_ctx_orig_yarn=4096;p.cparams.rope_freq_base=10000.f;p.cparams.rope_freq_scale=1.f;p.cparams.yarn_attn_factor=1.f;p.cparams.yarn_beta_fast=32.f;p.cparams.yarn_beta_slow=1.f;
  p.cparams.causal_attn=true;p.cparams.kv_unified=true;p.cparams.n_seq_max=1;p.cparams.n_threads=p.cparams.n_threads_batch=1;
  p.cb=[this](const llama_ubatch&,ggml_tensor*t,const char*n,int){std::string name=n;if(name=="norm")return;if(name=="Qcur"||name=="Kcur")name+=++seen[name]==1?"_projection":"_rope";ggml_set_output(t);stages[name]=t;};return p;}
 void allocate(ggml_cgraph*g){check(ggml_graph_n_nodes(g)<NODES,"graph capacity");max_nodes=std::max(max_nodes,ggml_graph_n_nodes(g));size_t size=0;phase="scheduler size query";ggml_backend_sched_reserve_size(e.sched,g,&size);check(size<=8*MiB,"attention reservation bound");phase="scheduler real reserve";check(ggml_backend_sched_reserve(e.sched,g),"real backend reservation");max_backend=std::max(max_backend,ggml_backend_sched_get_buffer_size(e.sched,e.cpu));check(max_backend<=8*MiB,"allocated backend bound");phase="scheduler graph assignment";check(ggml_backend_sched_alloc_graph(e.sched,g),"graph allocation");max_context=std::max(max_context,ggml_used_mem(result.get_ctx()));}
 Snapshot execute(SyntheticModel&m,const Batch&b,llama_kv_cache_context&memory,bool staged){auto p=params(m,b,memory);llama_adapter_loras loras;llama_adapter_cvec cvec;p.loras=&loras;p.cvec=&cvec;
  auto*x=ggml_new_tensor_2d(result.get_ctx(),GGML_TYPE_F32,D,b.u.n_tokens);ggml_set_output(x);stages["input"]=x;phase="native prefix construction";NativePrefix prefix(m,p,x,staged);ggml_set_output(prefix.mask);stages["mask"]=prefix.mask;auto*g=result.get_gf();phase="scheduler allocation";allocate(g);phase="native input setters";ggml_backend_tensor_set(x,b.u.embd,0,D*b.u.n_tokens*sizeof(float));result.set_inputs(&b.u);phase="native CPU compute";e.compute(g);phase="capture";
  state->complete=true;Snapshot out;for(auto&v:stages)if(v.second->type==GGML_TYPE_F32)out.emplace(v.first,read(ticket(v.first)));return out;
 }
 Capture post(SyntheticModel&m,const Batch&b,llama_kv_cache_context&memory,const Capture&r){auto p=params(m,b,memory);auto*x=ggml_new_tensor_2d(result.get_ctx(),GGML_TYPE_F32,D,b.u.n_tokens);llm_graph_context ctx(p);auto*y=native_postnorm(ctx,m,x);ggml_build_forward_expand(result.get_gf(),y);allocate(result.get_gf());ggml_backend_tensor_set(x,r.values.data(),0,r.values.size()*4);e.compute(result.get_gf());return capture(y);}
};
struct Run {Snapshot trace;std::vector<float>kv;size_t kv_bytes=0;};
Run evaluate(SyntheticModel&m,Engine&e,llama_kv_cache&kv,Batch&b,bool staged){phase="native slot selection";auto slots=kv.find_slot(b.u,false);check(!slots.empty(),"native KV slot");llama_kv_cache_context memory(&kv,{slots},{b.u});phase="native KV apply";check(memory.apply(),"native KV apply");check(memory.get_n_kv()==256,"native KV padding");Run r;
 {Session s(e);r.trace=s.execute(m,b,memory,staged);}if(staged){auto residual=r.trace.at("ffn_inp");Session s(e);r.trace["ffn_norm"]=s.post(m,b,memory,residual);}
 for(auto&v:kv.memory_breakdown())r.kv_bytes+=v.second;check(ggml_nbytes(kv.get_k_storage(0))==MiB&&r.kv_bytes<=2*MiB+4096,"actual KV allocation");
 ggml_init_params init{65536,nullptr,true};ggml_context_ptr view{ggml_init(init)};auto*k=memory.get_k(view.get(),0);auto*v=memory.get_v(view.get(),0);check(k->type==GGML_TYPE_F16&&v->type==GGML_TYPE_F16,"F16 cache");
 for(int tok=0;tok<=b.u.pos[b.u.n_tokens-1];tok++)for(int h=0;h<H;h++)for(int i=0;i<HD;i++){r.kv.push_back(ggml_get_f32_nd(k,i,h,tok,0));r.kv.push_back(ggml_get_f32_nd(v,tok,h,i,0));}
 const auto&cells=kv.get_cells(0);for(int i=0;i<=b.u.pos[b.u.n_tokens-1];i++)check(!cells.is_empty(i)&&cells.seq_has(i,0)&&cells.pos_get(i)==i,"original KV cell identity");return r;}
std::unique_ptr<llama_kv_cache>make_kv(SyntheticModel&m,int capacity=256){check(capacity==256,"fixed KV capacity");return std::make_unique<llama_kv_cache>(m,false,m.hparams,GGML_TYPE_F16,GGML_TYPE_F16,true,false,true,capacity,1,0,LLAMA_SWA_TYPE_NONE,nullptr,[](int i){return i==0;},nullptr,nullptr);}
void mask_and_rotation(const Run&r,int token){auto&mask=r.trace.at("mask").values;for(int i=0;i<256;i++)check(i<=token?mask[i]==0.f:std::isinf(mask[i])&&mask[i]<0,"native causal mask");
 auto&p=r.trace.at("kq_soft_max").values;for(int h=0;h<H;h++){check(p[h*256]>0,"previous KV read probability");if(token){check(p[h*256+1]>0,"current KV probability");minimum_prior_probability=std::min(minimum_prior_probability,double(p[h*256]));}}
 auto&q=r.trace.at("Qcur_normed").values;auto&rope=r.trace.at("Qcur_rope").values;double delta=0;for(size_t i=0;i<q.size();i++)delta=std::max(delta,std::abs(double(q[i])-rope[i]));check(token?delta>1e-4:delta==0,"NEOX position behavior");if(token)position1_delta=delta;}
void kv_conversion(const Run&r,int token){auto&k=r.trace.at("Kcur_rope").values;auto&v=r.trace.at("Vcur").values;for(int i=0;i<D;i++){float expected_k=ggml_fp16_to_fp32(ggml_fp32_to_fp16(k[i]));float expected_v=ggml_fp16_to_fp32(ggml_fp32_to_fp16(v[i]));check(r.kv[token*2*D+2*i]==expected_k&&r.kv[token*2*D+2*i+1]==expected_v,"native F16 KV write/readback");}}
void prefill_compare(const Run&seq,const Run&prefill,int token){for(auto&entry:seq.trace){auto&full=prefill.trace.at(entry.first);auto&single=entry.second;int axis=(entry.first=="Qcur_rope"||entry.first=="Kcur_rope"||entry.first=="Vcur")?2:1;
 for(size_t i=0;i<single.values.size();i++){size_t n=i,idx=0,stride=1;std::array<int64_t,4>coords{};for(int d=0;d<4;d++){coords[d]=n%single.dims[d];n/=single.dims[d];if(d==axis)coords[d]=token;idx+=coords[d]*stride;stride*=full.dims[d];}
  if(entry.first=="kq"&&coords[0]>token)continue; // future/padding logits are unobservable after masking
  float x=single.values[i],y=full.values.at(idx);if(std::isinf(x)||std::isinf(y)){check(x==y,"prefill causal mask parity");continue;}double a=std::abs(double(x)-y);check(std::isfinite(x)&&std::isfinite(y),"prefill finite stage");prefill_max=std::max(prefill_max,a);prefill_relative=std::max(prefill_relative,a/std::max(1e-12,std::abs(double(x))));prefill_squares+=a*a;++prefill_values;prefill_exact&=std::memcmp(&x,&y,4)==0;check(a<=2e-5+1e-5*std::abs(double(x)),"prefill numeric discrepancy");
 }} }
uint64_t weight_digest(SyntheticModel&m){auto&l=m.layers[0];uint64_t h=1469598103934665603ull;for(auto*t:{l.wq,l.wk,l.wv,l.wo,l.attn_norm,l.attn_q_norm,l.attn_k_norm,l.ffn_norm})for(size_t i=0;i<ggml_nbytes(t);i++){h^=static_cast<const uint8_t*>(t->data)[i];h*=1099511628211ull;}return h;}
size_t compared=0,stages_compared=0;double maximum=0;
void compare(const Run&a,const Run&b){check(a.trace.size()==b.trace.size(),"stage inventory");for(auto&v:a.trace){auto&t=b.trace.at(v.first);check(v.second.dims==t.dims&&v.second.values.size()==t.values.size(),"stage shape parity");
 for(size_t i=0;i<t.values.size();i++){float x=v.second.values[i],y=t.values[i];if(std::isinf(x)||std::isinf(y)){check(x==y,"mask infinity parity");++special_values;continue;}check(std::isfinite(x)&&std::isfinite(y),"finite native stage");double error=std::abs(double(x)-y);maximum=std::max(maximum,error);primary_relative=std::max(primary_relative,error/std::max(1e-12,std::abs(double(x))));primary_squares+=error*error;check(std::memcmp(&x,&y,4)==0,"first native stage divergence");++compared;}++stages_compared;}
 check(a.kv.size()==b.kv.size()&&std::memcmp(a.kv.data(),b.kv.data(),a.kv.size()*4)==0,"F16 KV parity");}
}
int main(int argc,char**argv){AddVectoredExceptionHandler(1,crash);try{
 check(PLAN<=CEILING&&ggml_tensor_overhead()==368,"component/source ABI preflight");
 if(argc==2&&std::string(argv[1])=="--plan"){std::printf("{\"component_plan\":%zu,\"ceiling\":%zu,\"kv_payload\":2097152,\"scheduler_capacity\":128}\n",PLAN,CEILING);return 0;}
 check(argc==2&&std::string(argv[1])=="--synthetic-attention","explicit fixture invocation required");
 MEMORYSTATUSEX memory{};memory.dwLength=sizeof(memory);check(GlobalMemoryStatusEx(&memory)&&memory.ullAvailPhys>=3ull*1024*MiB,"available RAM below3GiB");
 check(ggml_blck_size(GGML_TYPE_Q4_K)==256&&ggml_type_size(GGML_TYPE_Q4_K)==144&&ggml_blck_size(GGML_TYPE_Q6_K)==256&&ggml_type_size(GGML_TYPE_Q6_K)==210,"native quantization layout");
 SyntheticModel model;Weights weights(model);auto source_digest=weight_digest(model);Run reference[2],candidate[2];
 for(int path=0;path<2;path++){Engine e;llama_kv_cache kv(model,false,model.hparams,GGML_TYPE_F16,GGML_TYPE_F16,true,false,true,256,1,0,LLAMA_SWA_TYPE_NONE,nullptr,[](int i){return i==0;},nullptr,nullptr);
  for(int pos=0;pos<2;pos++){Batch b(pos,1);auto r=evaluate(model,e,kv,b,path!=0);if(path)candidate[pos]=std::move(r);else reference[pos]=std::move(r);}}
 for(int i=0;i<2;i++)compare(reference[i],candidate[i]);
 passed.push_back("one_token_native_reference_staged_exact");passed.push_back("sequential_two_token_reference_staged_exact");
 for(int i=0;i<2;i++){mask_and_rotation(reference[i],i);kv_conversion(reference[i],i);}passed.push_back("causal_masks_and_prior_token_probability");passed.push_back("position0_identity_position1_NEOX_rotation");passed.push_back("native_F16_KV_roundtrip");
 check(std::memcmp(reference[0].kv.data(),reference[1].kv.data(),reference[0].kv.size()*4)==0,"earlier KV changed");passed.push_back("earlier_KV_survives_context_reconstruction");
 {Engine e;auto kv=make_kv(model);Batch b(0,2);auto pf=evaluate(model,e,*kv,b,false);prefill_compare(reference[0],pf,0);prefill_compare(reference[1],pf,1);check(reference[1].kv.size()==pf.kv.size()&&std::memcmp(reference[1].kv.data(),pf.kv.data(),pf.kv.size()*4)==0,"prefill KV equivalence");}passed.push_back("two_token_prefill_vs_sequential");
 for(int pos:{-1,256}){bool rejected=false;try{Batch b(pos,1);}catch(...){rejected=true;}check(rejected,"invalid position accepted");}passed.push_back("invalid_positions_rejected");
 for(int capacity:{0,255,257}){bool rejected=false;try{auto kv=make_kv(model,capacity);}catch(...){rejected=true;}check(rejected,"invalid capacity accepted");}passed.push_back("invalid_KV_capacity_rejected");
 for(int abort_at:{1,3}){Engine e;auto kv=make_kv(model);Batch b(0,1);e.abort_at=abort_at;bool rejected=false;try{evaluate(model,e,*kv,b,true);}catch(...){rejected=true;}check(rejected&&e.aborts>=abort_at&&!e.active&&e.release_guard_seen,"native cancellation/guard");}passed.push_back("native_abort_and_completion_guard");
 {Engine e;e.cancelled=true;bool rejected=false;try{e.compute(nullptr);}catch(...){rejected=true;}check(rejected&&e.calls==0&&!e.active,"cancel before CPU entry");}passed.push_back("cancellation_before_evaluation");
 {Engine e;auto kv=make_kv(model);Batch b(0,1);auto recovered=evaluate(model,e,*kv,b,true);compare(reference[0],recovered);}passed.push_back("fresh_KV_and_context_recovery_after_abort");
 {Engine e;Session s(e);auto*row=ggml_view_2d(weights.context.get(),model.layers[0].wq,D,1,model.layers[0].wq->nb[1],0);auto*idx=ggml_new_tensor_1d(s.result.get_ctx(),GGML_TYPE_I32,1);auto*out=ggml_get_rows(s.result.get_ctx(),row,idx);ggml_set_output(out);ggml_build_forward_expand(s.result.get_gf(),out);s.allocate(s.result.get_gf());int32_t slot=0;ggml_backend_tensor_set(idx,&slot,0,4);e.compute(s.result.get_gf());auto decoded=capture(out);check(decoded.values.size()==D,"native Q4_K get_rows shape");for(int i=0;i<D;i++)check(std::isfinite(decoded.values[i])&&std::abs(decoded.values[i]-float(((i*13+19)%97)-48)/4096.f)<0.003,"native embedding row decode");}passed.push_back("native_Q4K_single_row_get_rows");
 {Engine e;auto kv=make_kv(model);Batch b(0,1);auto slots=kv->find_slot(b.u,false);llama_kv_cache_context memory(kv.get(),{slots},{b.u});check(memory.apply(),"ticket KV apply");ViewTicket ticket;
  {Session s(e);auto out=s.execute(model,b,memory,false);ticket=s.ticket("ffn_norm");check(Session::read(ticket).values==out.at("ffn_norm").values,"live ticket");}
  bool rejected=false;try{Session::read(ticket);}catch(...){rejected=true;}check(rejected,"stale native view accepted");}passed.push_back("stale_tensor_view_rejected_after_teardown");
 {Engine e;e.active=true;bool rejected=false;try{e.reset();}catch(...){rejected=true;}e.active=false;check(rejected,"premature release accepted");e.calls=16;rejected=false;try{e.compute(nullptr);}catch(...){rejected=true;}check(rejected&&!e.active&&e.calls==16,"evaluation17guard");}passed.push_back("premature_release_and_replay_cap_guards");
 check(live_engines==0&&live_sessions==0,"native teardown counters");check(weight_digest(model)==source_digest,"synthetic weights changed");passed.push_back("native_context_backend_teardown");passed.push_back("quantized_weight_bytes_unchanged");
 PROCESS_MEMORY_COUNTERS_EX pm{};pm.cb=sizeof(pm);check(GetProcessMemoryInfo(GetCurrentProcess(),reinterpret_cast<PROCESS_MEMORY_COUNTERS*>(&pm),sizeof(pm)),"read-only memory diagnostics");
 MEMORYSTATUSEX after{};after.dwLength=sizeof(after);check(GlobalMemoryStatusEx(&after),"available RAM after");
 std::printf("{\"synthetic_weights\":true,\"stage_comparisons\":%zu,\"values\":%zu,\"max_abs\":%.17g,\"prefill_max_abs\":%.17g,\"prefill_max_relative\":%.17g,\"prefill_rmse\":%.17g,\"prefill_values\":%zu,\"prefill_bit_exact\":%s,\"weight_backing_bytes\":%zu,\"weight_metadata_used\":%zu,\"scheduler_peak_buffer\":%zu,\"graph_context_used_peak\":%zu,\"graph_nodes_max\":%d,\"kv_bytes\":%zu,\"private_bytes_sample\":%zu,\"peak_commit_counter\":%zu,\"working_set_sample\":%zu,\"peak_working_set\":%zu,\"component_plan\":%zu,\"ceiling\":%zu,\"tests_passed\":[",stages_compared,compared,maximum,prefill_max,prefill_relative,std::sqrt(prefill_squares/std::max<size_t>(1,prefill_values)),prefill_values,prefill_exact?"true":"false",ggml_backend_buffer_get_size(weights.buffer.get()),weights.used,max_backend,max_context,max_nodes,reference[1].kv_bytes,pm.PrivateUsage,pm.PeakPagefileUsage,pm.WorkingSetSize,pm.PeakWorkingSetSize,PLAN,CEILING);
 for(size_t i=0;i<passed.size();i++)std::printf("%s\"%s\"",i?",":"",passed[i].c_str());std::printf("],\"primary_max_relative\":%.17g,\"primary_rmse\":%.17g,\"mask_infinities_compared\":%zu,\"position1_rotation_max_delta\":%.17g,\"minimum_previous_token_probability\":%.17g,\"available_ram_before\":%llu,\"available_ram_after\":%llu,\"live_engines_end\":%d,\"live_sessions_end\":%d,\"reference_stages\":[",primary_relative,std::sqrt(primary_squares/std::max<size_t>(1,compared)),special_values,position1_delta,minimum_prior_probability,static_cast<unsigned long long>(memory.ullAvailPhys),static_cast<unsigned long long>(after.ullAvailPhys),live_engines.load(),live_sessions.load());
 for(int token=0;token<2;token++){if(token)std::printf(",");std::printf("{");int stage=0;for(auto&v:reference[token].trace){std::printf("%s\"%s\":{\"dims\":[%lld,%lld,%lld,%lld],\"values\":[",stage++?",":"",v.first.c_str(),static_cast<long long>(v.second.dims[0]),static_cast<long long>(v.second.dims[1]),static_cast<long long>(v.second.dims[2]),static_cast<long long>(v.second.dims[3]));for(size_t j=0;j<v.second.values.size();j++){if(j)std::printf(",");float f=v.second.values[j];if(std::isinf(f))std::printf("null");else if(f==0&&std::signbit(f))std::printf("-0.0");else std::printf("%.9g",f);}std::printf("]}");}std::printf("}");}std::printf("]}\n");return 0;
 }catch(const std::exception&e){std::fprintf(stderr,"native attention preflight: %s\n",e.what());return 1;}}
