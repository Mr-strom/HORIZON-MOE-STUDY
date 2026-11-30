// Separate V1.9.4 Gate-A target. Uses pinned native MoE router, never executes FFNs.
#include "llama-graph.h"
#include "llama-cparams.h"
#include "ggml.h"
#include "ggml-cpu.h"
#include "ggml-backend.h"
#include <array>
#include <chrono>
#include <cmath>
#include <cstring>
#include <stdexcept>

namespace {
constexpr int D=2048,E=64,K=8;constexpr size_t BYTES=D*E*4;
constexpr uint64_t PLAN=12124160,CEILING=16*1048576;
void check(bool yes,const char*why){if(!yes)throw std::runtime_error(why);}
uint64_t arena(){return ggml_tensor_overhead()*4096+ggml_graph_overhead_custom(4096,false);}
using Clock=std::chrono::steady_clock;
uint64_t ns(Clock::time_point t){return std::chrono::duration_cast<std::chrono::nanoseconds>(Clock::now()-t).count();}
struct Cpu{ggml_backend_t b=ggml_backend_cpu_init();int calls=0;
 Cpu(){check(b,"CPU init");ggml_backend_cpu_set_n_threads(b,1);}
 void compute(ggml_cgraph*g){check(++calls<=16,"16-eval guard");check(ggml_backend_graph_compute(b,g)==GGML_STATUS_SUCCESS,"CPU status");ggml_backend_synchronize(b);}
 ~Cpu(){ggml_backend_free(b);}
};
struct Capture {std::array<uint32_t,144> bits{};};
uint32_t bits(float x){uint32_t b;check(std::isfinite(x),"nonfinite router value");std::memcpy(&b,&x,4);return b;}
void capture(Capture&out,ggml_tensor*logits,ggml_tensor*probs,ggml_tensor*ids,ggml_tensor*weights){
 check(logits&&probs&&ids&&weights&&ggml_nelements(logits)==E&&ggml_nelements(probs)==E&&ggml_nelements(ids)==K&&ggml_nelements(weights)==K,"router output geometry");
 for(int i=0;i<E;i++){out.bits[i]=bits(ggml_get_f32_1d(logits,i));out.bits[E+i]=bits(ggml_get_f32_1d(probs,i));}
 for(int i=0;i<K;i++){int id=ggml_get_i32_1d(ids,i);check(id>=0&&id<E,"original expert ID");out.bits[2*E+i]=id;out.bits[2*E+K+i]=bits(ggml_get_f32_1d(weights,i));}
}
void inputs(ggml_context*c,const uint8_t*data,ggml_tensor*&x,ggml_tensor*&router){
 ggml_set_no_alloc(c,false);x=ggml_new_tensor_2d(c,GGML_TYPE_F32,D,1);router=ggml_new_tensor_2d(c,GGML_TYPE_F32,D,E);
 check(x&&router&&router->data&&reinterpret_cast<uintptr_t>(router->data)%16==0,"owned router buffer");
 std::memcpy(router->data,data,BYTES);
 for(int i=0;i<D;i++)ggml_set_f32_1d(x,i,float((37*i+11)%127-63)/64.f);
}
struct RouterDone{};
struct Stop: horizon_cpu_provider_i { Cpu&cpu;Capture&out;ggml_tensor*logits=nullptr,*probs=nullptr;bool done=false;
 Stop(Cpu&b,Capture&o):cpu(b),out(o){}
 ggml_tensor*stage(ggml_context*,ggml_cgraph*g,ggml_tensor*&ids,ggml_tensor**weights,ggml_tensor*,ggml_tensor*,ggml_tensor*) override{
  cpu.compute(g);check(weights&&*weights,"native selected weights");capture(out,logits,probs,ids,*weights);done=true;throw RouterDone{};
 }
 ggml_tensor*experts(ggml_tensor*)override{throw std::runtime_error("Gate A must never request experts");}
};
}
extern "C" __declspec(dllexport) uint64_t hzn194_router_plan(){
 if(arena()>2*1048576||arena()<BYTES+262144||PLAN>CEILING)return 0;return PLAN;
}
extern "C" __declspec(dllexport) int hzn194_router(const uint8_t*data,size_t size,uint32_t*out,size_t count,uint64_t*metrics,size_t nm){
 try{
  check(hzn194_router_plan()!=0&&data&&size==BYTES&&out&&count==144&&metrics&&nm==8,"router preflight");
  for(size_t i=0;i<BYTES;i+=4){float x;std::memcpy(&x,data+i,4);check(std::isfinite(x),"nonfinite F32 weight");}
  Capture reference,native;Cpu cpu;auto total=Clock::now();
  {llm_graph_result res(4096);ggml_tensor*x,*router;inputs(res.get_ctx(),data,x,router);auto*c=res.get_ctx();
   auto*logits=ggml_mul_mat(c,router,x);auto*probs=ggml_soft_max(c,logits);auto*ids=ggml_argsort_top_k(c,probs,K);
   auto*weights=ggml_get_rows(c,ggml_reshape_3d(c,probs,1,E,1),ids);ggml_build_forward_expand(res.get_gf(),weights);
   auto t=Clock::now();cpu.compute(res.get_gf());metrics[0]=ns(t);capture(reference,logits,probs,ids,weights);
   check(std::memcmp(router->data,data,BYTES)==0,"reference router bytes changed");metrics[2]=ggml_used_mem(c);
  }
  {llm_graph_result res(4096);auto*c=res.get_ctx();ggml_set_no_alloc(c,true);
   auto*gate=ggml_new_tensor_3d(c,GGML_TYPE_Q4_K,D,1024,E);auto*up=ggml_new_tensor_3d(c,GGML_TYPE_Q4_K,D,1024,E);auto*down=ggml_new_tensor_3d(c,GGML_TYPE_Q6_K,1024,D,E);
   check(!gate->data&&!up->data&&!down->data,"no expert weight allocation at Gate A");ggml_tensor*x,*router;inputs(c,data,x,router);
   llama_adapter_loras loras;llm_graph_params p{};p.arch=LLM_ARCH_OLMOE;p.hparams.n_embd=D;p.hparams.n_layer_all=1;p.hparams.n_expert=E;p.hparams.n_expert_used_arr.fill(K);p.hparams.n_head_arr.fill(16);p.hparams.n_head_kv_arr.fill(16);p.hparams.n_ff_arr.fill(1024);p.hparams.n_embd_head_k_full=128;p.hparams.n_embd_head_v_full=128;p.hparams.n_rot_full=128;p.hparams.n_expert_groups=1;p.cparams.n_ctx=2048;p.ubatch.n_tokens=1;p.n_outputs=1;p.res=&res;p.backend_cpu=cpu.b;p.loras=&loras;
   Stop stop(cpu,native);p.horizon_provider=&stop;p.cb=[&](const llama_ubatch&,ggml_tensor*t,const char*name,int){if(!std::strcmp(name,"ffn_moe_logits"))stop.logits=t;if(!std::strcmp(name,"ffn_moe_probs"))stop.probs=t;};
   llm_graph_context ctx(p);auto t=Clock::now();
   try{ctx.build_moe_ffn(x,router,up,gate,down,nullptr,E,K,LLM_FFN_SILU,false,1.f,LLAMA_EXPERT_GATING_FUNC_TYPE_SOFTMAX,0);throw std::runtime_error("native router stop hook not reached");}catch(const RouterDone&){check(stop.done,"router completion");}
   metrics[1]=ns(t);metrics[3]=ggml_used_mem(c);check(std::memcmp(router->data,data,BYTES)==0,"native router bytes changed");
  }
  check(reference.bits==native.bits,"first divergent native router trace; suppress output");std::memcpy(out,native.bits.data(),sizeof(native.bits));
  metrics[4]=arena();metrics[5]=PLAN;metrics[6]=cpu.calls;metrics[7]=ns(total);return 0;
 }catch(...){return -1;}
}
