// Research-only adapter to the actual pinned llm_graph_context builder.
// V1.9.3R: isolated native-method target; no production graph/loader changes.
// No model loader/server, file source, GPU or production binary modifications.
#include "llama-graph.h"
#include "llama-cparams.h"
#include "ggml.h"
#include "ggml-impl.h"
#include "ggml-cpu.h"
#include "ggml-backend.h"
#include <array>
#include <chrono>
#include <cstring>
#include <memory>
#include <stdexcept>
#include <windows.h>
#include <psapi.h>
#include <atomic>

namespace {
constexpr int D=256,E=64,K=8;
constexpr size_t lengths[3]={36864,36864,53760};
constexpr uint64_t LIMIT=48ull*1024*1024;
std::atomic<unsigned>live_contexts{0},live_backends{0};
struct ContextLifetime{ContextLifetime(){++live_contexts;}~ContextLifetime(){--live_contexts;}};
using Clock=std::chrono::steady_clock;
uint64_t ns(Clock::time_point s){return std::chrono::duration_cast<std::chrono::nanoseconds>(Clock::now()-s).count();}
using Ref=int(*)(void*,int,int,int,uint8_t*,size_t);
using Bind=int(*)(void*,int,int,int,const int32_t*,const float*,int32_t*,uint8_t*,size_t,uint8_t*,size_t,uint8_t*,size_t);
using Cancel=int(*)(void*);
void require(bool ok,const char*why){if(!ok)throw std::runtime_error(why);}
uint64_t arena(int nodes){return ggml_tensor_overhead()*nodes+ggml_graph_overhead_custom(nodes,false);}
uint64_t memory_plan(){
 require(ggml_blck_size(GGML_TYPE_Q4_K)==256&&ggml_type_size(GGML_TYPE_Q4_K)==144&&ggml_blck_size(GGML_TYPE_Q6_K)==256&&ggml_type_size(GGML_TYPE_Q6_K)==210,"native quant layout");
 require(arena(32768)<=16*1024*1024&&arena(8192)<=4*1024*1024,"native arena preflight");
 require(arena(32768)>=ggml_graph_overhead_custom(32768,false)+8159232+262144+ggml_tensor_overhead()*512,"reference arena reserve");
 require(arena(8192)>=ggml_graph_overhead_custom(8192,false)+1019904+262144+ggml_tensor_overhead()*512,"candidate arena reserve");
 require(sizeof(llm_graph_params)+sizeof(llm_graph_context)+sizeof(llm_graph_result)<2*1024*1024,"native metadata preflight");
 constexpr uint64_t total=8159232+1019904+20*1024*1024+8*1024*1024+4*1024*1024+2*1024*1024+65536;
 require(total<=LIMIT,"native named ceiling");return total;
}
struct Backend{
 ggml_backend_t b=ggml_backend_cpu_init();int calls=0;Cancel cancel;void*user;
 Backend(Cancel c,void*u):cancel(c),user(u){require(b,"CPU backend");++live_backends;ggml_backend_cpu_set_n_threads(b,1);ggml_backend_cpu_set_abort_callback(b,abort,this);}
 static bool abort(void*p){auto&s=*static_cast<Backend*>(p);return s.cancel&&s.cancel(s.user);}
 void compute(ggml_cgraph*g){require(++calls<=16,"native replay cap");require(!abort(this),"cancel before CPU");auto status=ggml_backend_graph_compute(b,g);ggml_backend_synchronize(b);require(status==GGML_STATUS_SUCCESS&&!abort(this),"CPU failed/cancelled");}
 ~Backend(){ggml_backend_cpu_set_abort_callback(b,nullptr,nullptr);ggml_backend_free(b);--live_backends;}
};
struct Provider: horizon_cpu_provider_i{
 Bind bind;void*user;int epoch;int layer=0;ggml_context*ctx=nullptr;
 std::array<ggml_tensor*,3>original{},selected{};ggml_tensor*slots=nullptr;
 std::array<int32_t,K>ids{};std::array<float,K>gates{};
 std::atomic<int>failure{0};uint64_t provider_ns=0,copied=0;int resolved=0;using Clock=std::chrono::steady_clock;
 Provider(Bind fn,void*u,int ep):bind(fn),user(u),epoch(ep){}
 static void resolve_op(ggml_tensor*dst,const ggml_tensor*idst,const ggml_tensor*gw,int ith,int nth,void*ud)noexcept{
  auto&s=*static_cast<Provider*>(ud);if(ith!=0||nth!=1)return;
  try{
   if(ggml_nelements(idst)!=K||ggml_nelements(gw)!=K||!dst->data||!s.selected[0]||!s.selected[1]||!s.selected[2])throw std::runtime_error("execution-time route shape");
   for(int i=0;i<K;i++){s.ids[i]=ggml_get_i32_nd(idst,i,0,0,0);s.gates[i]=ggml_get_f32_nd(gw,0,i,0,0);if(s.ids[i]<0||s.ids[i]>=E)throw std::runtime_error("execution-time expert ID");}
   auto t=Clock::now();
   if(s.bind(s.user,0,s.epoch,s.layer,s.ids.data(),s.gates.data(),static_cast<int32_t*>(dst->data),
      static_cast<uint8_t*>(s.selected[0]->data),lengths[0]*K,
      static_cast<uint8_t*>(s.selected[1]->data),lengths[1]*K,
      static_cast<uint8_t*>(s.selected[2]->data),lengths[2]*K)!=1)throw std::runtime_error("Rust cache bind failed");
   s.provider_ns=std::chrono::duration_cast<std::chrono::nanoseconds>(Clock::now()-t).count();s.copied=127488*K;s.resolved=1;
  }catch(...){s.failure.store(1,std::memory_order_release);if(dst->data)std::memset(dst->data,0,ggml_nbytes(dst));for(auto*w:s.selected)if(w&&w->data)std::memset(w->data,0,ggml_nbytes(w));}
 }
 static void projection_op(ggml_tensor*dst,int ith,int nth,void*ud)noexcept{
  auto&s=*static_cast<Provider*>(ud);if(ith!=0||nth!=1)return;
  try{if(s.failure.load(std::memory_order_acquire)||!dst->data||s.bind(s.user,1,s.epoch,s.layer,s.ids.data(),s.gates.data(),static_cast<int32_t*>(s.slots->data),
      static_cast<uint8_t*>(s.selected[0]->data),lengths[0]*K,
      static_cast<uint8_t*>(s.selected[1]->data),lengths[1]*K,
      static_cast<uint8_t*>(s.selected[2]->data),lengths[2]*K)!=1)throw std::runtime_error("lease payload verification failed");
  }catch(...){s.failure.store(1,std::memory_order_release);if(dst->data)std::memset(dst->data,0,ggml_nbytes(dst));}
 }
 ggml_tensor*stage(ggml_context*,ggml_cgraph*,ggml_tensor*,ggml_tensor*,ggml_tensor*,ggml_tensor*,int)override{return nullptr;}
 ggml_tensor*experts(ggml_tensor*w,int il)override{return experts_execution(w,slots,il);}
 ggml_tensor*stage_execution(ggml_context*c,ggml_cgraph*,ggml_tensor*sel,ggml_tensor*route_weights,ggml_tensor*up,ggml_tensor*gate,ggml_tensor*down,int il)override{
  require(il>=0&&il<16&&ggml_nelements(sel)==K&&ggml_nelements(route_weights)==K,"native route metadata");ctx=c;layer=il;original={gate,up,down};
  for(int r=0;r<3;r++)require(original[r]&&original[r]->type==(r==2?GGML_TYPE_Q6_K:GGML_TYPE_Q4_K)&&original[r]->ne[0]==D&&original[r]->ne[1]==D&&original[r]->ne[2]==E,"native source descriptor");
  slots=ggml_map_custom2(c,sel,route_weights,resolve_op,1,this);require(slots&&slots->type==GGML_TYPE_I32&&ggml_nelements(slots)==K,"execution-time slot node");
  for(int r=0;r<3;r++){ggml_tensor*args[]={slots};selected[r]=ggml_custom_4d(c,original[r]->type,D,D,K,1,args,1,projection_op,1,this);require(selected[r]&&ggml_nbytes(selected[r])==lengths[r]*K&&ggml_is_contiguous(selected[r]),"selected custom tensor layout");}
  return slots;
 }
 ggml_tensor*experts_execution(ggml_tensor*w,ggml_tensor*requested_slots,int il)override{require(il==layer&&requested_slots==slots,"provider layer/slot identity");for(int r=0;r<3;r++)if(w==original[r])return selected[r];throw std::runtime_error("unknown native projection");}
 void check(){require(!failure.load(std::memory_order_acquire),"execution-time callback failure");require(bind(user,1,epoch,layer,ids.data(),gates.data(),static_cast<int32_t*>(slots->data),static_cast<uint8_t*>(selected[0]->data),lengths[0]*K,static_cast<uint8_t*>(selected[1]->data),lengths[1]*K,static_cast<uint8_t*>(selected[2]->data),lengths[2]*K)==1,"provider post-compute verification");}
};
}
extern "C" __declspec(dllexport) uint64_t hzn_seam_plan(){try{return memory_plan();}catch(...){return 0;}}
extern "C" __declspec(dllexport) uint64_t hzn_seam_live(){return uint64_t(live_contexts.load())|(uint64_t(live_backends.load())<<32);}
extern "C" __declspec(dllexport) int hzn_seam_info(uint64_t*out,size_t count){if(!out||count!=5)return -1;try{out[0]=memory_plan();out[1]=arena(32768);out[2]=arena(8192);out[3]=sizeof(llm_graph_params)+sizeof(llm_graph_context)+sizeof(llm_graph_result);out[4]=64;return 0;}catch(...){return -1;}}
extern "C" __declspec(dllexport) int hzn_seam_run_layered(int staged,int pattern,int epoch,Ref ref,Bind bind,Cancel cancel,void*user,float*out,size_t count,int32_t*out_ids,float*out_weights,float*out_logits,uint64_t*metrics,size_t nm){
 try{
  memory_plan();require((staged==0||staged==1)&&pattern>=0&&pattern<6&&epoch>0&&ref&&bind&&cancel&&out&&count==10496&&out_ids&&out_weights&&out_logits&&metrics&&nm>=16,"fixed native arguments");require(!cancel(user),"cancelled before native construction");
  auto start=Clock::now();ContextLifetime lifetime;llm_graph_result result(staged?8192:32768);Backend backend(cancel,user);auto*c=result.get_ctx();require(c,"native graph context");ggml_set_no_alloc(c,staged!=0);
  std::array<ggml_tensor*,3>w{};for(int r=0;r<3;r++){
   w[r]=ggml_new_tensor_3d(c,r==2?GGML_TYPE_Q6_K:GGML_TYPE_Q4_K,D,D,E);require(ggml_nbytes(w[r])==lengths[r]*E,"reference native layout");
   if(!staged)for(int e=0;e<E;e++)require(ref(user,0,e,r,static_cast<uint8_t*>(w[r]->data)+e*lengths[r],lengths[r])==1,"reference source copy");
  }
  ggml_set_no_alloc(c,false);auto*x=ggml_new_tensor_2d(c,GGML_TYPE_F32,D,1);auto*router=ggml_new_tensor_2d(c,GGML_TYPE_F32,D,E);auto*xp=static_cast<float*>(x->data);auto*rp=static_cast<float*>(router->data);std::memset(rp,0,D*E*4);
  for(int i=0;i<D;i++)xp[i]=i<4?(i==pattern%4?1.f:0.f):float((i*5+pattern*3)%31)/128.f-15.f/128.f;
  constexpr int hot[K]={53,7,41,2,60,19,33,11};
  for(int e=0;e<E;e++)for(int col=0;col<4;col++){
   int rank=-1;for(int k=0;k<K;k++)if(hot[k]==e)rank=k;
   rp[e*D+col]=pattern==3?0.f:pattern==2?(rank>=0?1.f+float(8-rank)/1048576.f:-1.f):col==0?(rank>=0?2.f-float(rank)/8.f:-2.f):float((e*17+col*11)%64)/32.f-1.f;
  }
  llama_adapter_loras loras;llm_graph_params p{};p.arch=LLM_ARCH_OLMOE;p.hparams.n_embd=D;p.hparams.n_layer_all=1;p.hparams.n_expert=E;p.hparams.n_expert_used_arr.fill(K);p.hparams.n_head_arr.fill(4);p.hparams.n_head_kv_arr.fill(4);p.hparams.n_ff_arr.fill(D);p.hparams.n_embd_head_k_full=64;p.hparams.n_embd_head_v_full=64;p.hparams.n_rot_full=64;p.hparams.n_expert_groups=1;p.cparams.n_ctx=2048;p.ubatch.n_tokens=1;p.n_outputs=1;p.res=&result;p.backend_cpu=backend.b;p.loras=&loras;
  Provider provider(bind,user,epoch);p.horizon_provider=staged?&provider:nullptr;
  ggml_tensor*ids=nullptr,*weights=nullptr,*logits=nullptr;std::array<ggml_tensor*,6>stages{};
  p.cb=[&](const llama_ubatch&,ggml_tensor*t,const char*name,int){
   if(!std::strcmp(name,"ffn_moe_topk"))ids=t;
   if(!std::strcmp(name,"ffn_moe_weights"))weights=t;
   if(!std::strcmp(name,"ffn_moe_logits"))logits=t;
   constexpr const char*names[6]={"ffn_moe_gate","ffn_moe_up","ffn_moe_swiglu","ffn_moe_down","ffn_moe_weighted","ffn_moe_out"};for(int i=0;i<6;i++)if(!std::strcmp(name,names[i]))stages[i]=t;
  };
  llm_graph_context native(p);auto*sum=native.build_moe_ffn(x,router,w[1],w[0],w[2],nullptr,E,K,LLM_FFN_SILU,false,1.f,LLAMA_EXPERT_GATING_FUNC_TYPE_SOFTMAX,0);
  ggml_build_forward_expand(result.get_gf(),sum);uint64_t construct=ns(start);start=Clock::now();
  backend.compute(result.get_gf());uint64_t compute=ns(start);
  require(ids&&weights&&logits,"native routing capture");if(staged)provider.check();
  size_t at=0;for(int s=0;s<6;s++){auto*t=stages[s];require(t&&t->type==GGML_TYPE_F32&&ggml_nelements(t)==(s==5?D:D*K),"native stage metadata");for(int j=0;j<(s==5?1:K);j++)for(int i=0;i<D;i++)out[at++]=ggml_get_f32_nd(t,i,j,0,0);}
  for(int i=0;i<K;i++){out_ids[i]=ggml_get_i32_nd(ids,i,0,0,0);out_weights[i]=ggml_get_f32_nd(weights,0,i,0,0);if(staged)require(out_ids[i]==provider.ids[i]&&std::memcmp(&out_weights[i],&provider.gates[i],4)==0,"native router changed after binding");}
  for(int i=0;i<E;i++)out_logits[i]=ggml_get_f32_nd(logits,i,0,0,0);
  if(!staged)for(int r=0;r<3;r++)for(int e=0;e<E;e++)require(ref(user,1,e,r,static_cast<uint8_t*>(w[r]->data)+e*lengths[r],lengths[r])==1,"reference weights mutated");
  metrics[0]=memory_plan();metrics[1]=arena(staged?8192:32768);metrics[2]=ggml_used_mem(c);metrics[3]=construct;metrics[4]=0;metrics[5]=compute;metrics[6]=0;metrics[7]=provider.provider_ns;metrics[8]=backend.calls;metrics[9]=staged?provider.copied:8159232;metrics[10]=staged?provider.resolved:0;
  metrics[11]=ggml_graph_n_nodes(result.get_gf());metrics[12]=sizeof(llm_graph_params)+sizeof(llm_graph_context)+sizeof(llm_graph_result);metrics[13]=staged?64:0;
  PROCESS_MEMORY_COUNTERS_EX pm{};pm.cb=sizeof(pm);if(GetProcessMemoryInfo(GetCurrentProcess(),reinterpret_cast<PROCESS_MEMORY_COUNTERS*>(&pm),sizeof(pm))){metrics[14]=pm.PrivateUsage;metrics[15]=pm.WorkingSetSize;}
  return 0;
 }catch(const std::exception&e){std::fprintf(stderr,"native seam: %.240s\n",e.what());return -1;}catch(...){return -2;}
}
