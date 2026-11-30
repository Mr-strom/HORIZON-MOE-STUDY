// V1.9.4 only: selected-resident reference vs Horizon cache, real router and top8.
#include "llama-graph.h"
#include "llama-cparams.h"
#include "ggml.h"
#include "ggml-cpu.h"
#include "ggml-backend.h"
#include "real-route.h"
#include <array>
#include <atomic>
#include <chrono>
#include <cmath>
#include <cstring>
#include <stdexcept>
#include <windows.h>
#include <psapi.h>

namespace {
constexpr int D=2048,F=1024,E=64,K=8;constexpr size_t R=524288,P=4079616,T=33161216;
constexpr size_t LEN[3]={1179648,1179648,1720320},OFF[3]={0,1179648,2359296};
constexpr uint64_t PLAN=256507904,CEILING=256ull*1048576,ARENA=64ull*1048576;
constexpr int NODES=131072;std::atomic<unsigned> live{0};
using Clock=std::chrono::steady_clock;uint64_t ns(Clock::time_point t){return std::chrono::duration_cast<std::chrono::nanoseconds>(Clock::now()-t).count();}
using Bind=int(*)(void*,int,const int32_t*,const float*,uint8_t*,size_t,uint8_t*,size_t,uint8_t*,size_t,int32_t*);
using Cancel=int(*)(void*);
void check(bool ok,const char*why){if(!ok)throw std::runtime_error(why);}
uint64_t available(){MEMORYSTATUSEX m{};m.dwLength=sizeof(m);return GlobalMemoryStatusEx(&m)?m.ullAvailPhys:0;}
uint64_t arena(){return ggml_tensor_overhead()*NODES+ggml_graph_overhead_custom(NODES,false);}
uint64_t plan(){
 check(PLAN<=CEILING&&arena()<=ARENA,"component ceiling");
 check(arena()>ggml_graph_overhead_custom(NODES,false)+32636928+R+2*1048576+ggml_tensor_overhead()*1024,"arena demand");
 check(sizeof(llm_graph_params)+sizeof(llm_graph_context)+sizeof(llm_graph_result)<2*1048576,"native metadata");
 check(ggml_blck_size(GGML_TYPE_Q4_K)==256&&ggml_type_size(GGML_TYPE_Q4_K)==144&&ggml_blck_size(GGML_TYPE_Q6_K)==256&&ggml_type_size(GGML_TYPE_Q6_K)==210,"quantized layout");return PLAN;
}
struct Lifetime{Lifetime(){++live;}~Lifetime(){--live;}};
struct Cpu{ggml_backend_t b=ggml_backend_cpu_init();Cancel cancel;void*state;int calls=0;
 Cpu(Cancel c,void*s):cancel(c),state(s){check(b,"CPU init");ggml_backend_cpu_set_n_threads(b,1);ggml_backend_cpu_set_abort_callback(b,abort,this);}
 static bool abort(void*p){auto&s=*static_cast<Cpu*>(p);return s.cancel(s.state)!=0;}
 void compute(ggml_cgraph*g){check(++calls<=16&&!abort(this),"cancel/replay guard");auto status=ggml_backend_graph_compute(b,g);ggml_backend_synchronize(b);check(status==GGML_STATUS_SUCCESS&&!abort(this),"CPU cancelled/failed");}
 ~Cpu(){ggml_backend_cpu_set_abort_callback(b,nullptr,nullptr);ggml_backend_free(b);}
};
struct Provider:horizon_cpu_provider_i{
 Cpu&cpu;ggml_context*c;const uint8_t*raw;bool cached,synthetic;Bind bind;void*state;
 std::array<ggml_tensor*,3>original{},bank{};ggml_tensor*logits=nullptr,*probs=nullptr;ggml_tensor*slots=nullptr;std::array<uint32_t,128>route_bits{};
 std::array<int32_t,K>ids{};std::array<float,K>gates{};uint64_t route_ns=0,read_ns=0,bind_ns=0,copied=0;
 Provider(Cpu&b,ggml_context*ctx,const uint8_t*p,bool cache,bool syn,Bind fn,void*s):cpu(b),c(ctx),raw(p),cached(cache),synthetic(syn),bind(fn),state(s){}
 void allocate(){for(int role=0;role<3;role++){bank[role]=ggml_new_tensor_3d(c,role==2?GGML_TYPE_Q6_K:GGML_TYPE_Q4_K,role==2?F:D,role==2?D:F,K);check(ggml_nbytes(bank[role])==LEN[role]*K&&bank[role]->nb[2]==LEN[role]&&reinterpret_cast<uintptr_t>(bank[role]->data)%16==0,"native selected geometry");}}
 void resident(){allocate();for(int role=0;role<3;role++)for(int i=0;i<K;i++)std::memcpy(static_cast<uint8_t*>(bank[role]->data)+i*LEN[role],raw+R+i*P+OFF[role],LEN[role]);copied=32636928;}
 ggml_tensor*stage(ggml_context*,ggml_cgraph*g,ggml_tensor*&selected,ggml_tensor**weights,ggml_tensor*up,ggml_tensor*gate,ggml_tensor*down)override{
  auto t=Clock::now();cpu.compute(g);route_ns=ns(t);t=Clock::now();check(weights&&*weights&&logits,"native routing capture");
  for(int i=0;i<K;i++){ids[i]=ggml_get_i32_1d(selected,i);gates[i]=ggml_get_f32_1d(*weights,i);check(ids[i]==REAL_IDS[i]&&std::isfinite(gates[i]),"original router ID");uint32_t bits;std::memcpy(&bits,&gates[i],4);if(!synthetic)check(bits==REAL_GATE_BITS[i],"Gate A weight bits");}
  check(probs,"native probabilities");for(int i=0;i<E;i++){float x=ggml_get_f32_1d(logits,i),p=ggml_get_f32_1d(probs,i);check(std::isfinite(x)&&std::isfinite(p),"finite router trace");std::memcpy(&route_bits[i],&x,4);std::memcpy(&route_bits[E+i],&p,4);if(!synthetic)check(route_bits[i]==REAL_LOGIT_BITS[i],"Gate A logits");}read_ns=ns(t);
  original={gate,up,down};for(int role=0;role<3;role++)check(original[role]&&original[role]->ne[2]==E&&original[role]->type==(role==2?GGML_TYPE_Q6_K:GGML_TYPE_Q4_K),"original projection descriptor");
  ggml_graph_clear(g);auto*freeze_ids=ggml_new_tensor_2d(c,GGML_TYPE_I32,K,1);auto*freeze_weights=ggml_new_tensor_3d(c,GGML_TYPE_F32,1,K,1);std::memcpy(freeze_ids->data,ids.data(),32);std::memcpy(freeze_weights->data,gates.data(),32);selected=freeze_ids;*weights=freeze_weights;
  slots=ggml_new_tensor_2d(c,GGML_TYPE_I32,K,1);for(int i=0;i<K;i++)ggml_set_i32_1d(slots,i,i);
  if(cached){allocate();t=Clock::now();check(bind(state,0,ids.data(),gates.data(),static_cast<uint8_t*>(bank[0]->data),LEN[0]*K,static_cast<uint8_t*>(bank[1]->data),LEN[1]*K,static_cast<uint8_t*>(bank[2]->data),LEN[2]*K,static_cast<int32_t*>(slots->data))==1,"cache binding");bind_ns=ns(t);copied=32636928;}
  verify();return slots;
 }
 void verify(){for(int role=0;role<3;role++)for(int i=0;i<K;i++)check(std::memcmp(static_cast<uint8_t*>(bank[role]->data)+i*LEN[role],raw+R+i*P+OFF[role],LEN[role])==0,"native quantized bytes changed");for(int i=0;i<K;i++)check(ggml_get_i32_1d(slots,i)==i,"original/slot map");}
 ggml_tensor*experts(ggml_tensor*w)override{for(int role=0;role<3;role++)if(w==original[role])return bank[role];throw std::runtime_error("unknown projection");}
};
}
extern "C" __declspec(dllexport) uint64_t hzn194_moe_plan(){try{return plan();}catch(...){return 0;}}
extern "C" __declspec(dllexport) uint64_t hzn194_moe_available(){return available();}
extern "C" __declspec(dllexport) uint64_t hzn194_moe_live(){return live.load();}
extern "C" __declspec(dllexport) int hzn194_moe(int candidate,int synthetic,const uint8_t*raw,size_t size,Bind bind,Cancel cancel,void*state,float*out,size_t count,int32_t*out_ids,float*out_gates,uint32_t*route_bits,size_t nr,uint64_t*metrics,size_t nm){
 try{
  plan();check(available()>=2ull*1024*1048576,"available RAM below 2 GiB");check((candidate==0||candidate==1)&&(synthetic==0||synthetic==1)&&raw&&size==T&&bind&&cancel&&state&&out&&count==59392&&out_ids&&out_gates&&route_bits&&nr==128&&metrics&&nm==16,"fixed MoE arguments");check(!cancel(state),"cancel before native");
  Lifetime lifetime;auto start=Clock::now();llm_graph_result result(NODES);Cpu cpu(cancel,state);auto*c=result.get_ctx();ggml_set_no_alloc(c,true);
  auto*gate=ggml_new_tensor_3d(c,GGML_TYPE_Q4_K,D,F,E);auto*up=ggml_new_tensor_3d(c,GGML_TYPE_Q4_K,D,F,E);auto*down=ggml_new_tensor_3d(c,GGML_TYPE_Q6_K,F,D,E);check(!gate->data&&!up->data&&!down->data,"no full64 expert allocation");
  ggml_set_no_alloc(c,false);auto*x=ggml_new_tensor_2d(c,GGML_TYPE_F32,D,1);auto*router=ggml_new_tensor_2d(c,GGML_TYPE_F32,D,E);std::memcpy(router->data,raw,R);for(int i=0;i<D;i++)ggml_set_f32_1d(x,i,float((37*i+11)%127-63)/64.f);
  llama_adapter_loras loras;llm_graph_params p{};p.arch=LLM_ARCH_OLMOE;p.hparams.n_embd=D;p.hparams.n_layer_all=1;p.hparams.n_expert=E;p.hparams.n_expert_used_arr.fill(K);p.hparams.n_head_arr.fill(16);p.hparams.n_head_kv_arr.fill(16);p.hparams.n_ff_arr.fill(F);p.hparams.n_embd_head_k_full=128;p.hparams.n_embd_head_v_full=128;p.hparams.n_rot_full=128;p.hparams.n_expert_groups=1;p.cparams.n_ctx=2048;p.ubatch.n_tokens=1;p.n_outputs=1;p.res=&result;p.backend_cpu=cpu.b;p.loras=&loras;
  Provider provider(cpu,c,raw,candidate!=0,synthetic!=0,bind,state);if(!candidate)provider.resident();p.horizon_provider=&provider;std::array<ggml_tensor*,6>stages{};
  p.cb=[&](const llama_ubatch&,ggml_tensor*t,const char*name,int){if(!std::strcmp(name,"ffn_moe_logits"))provider.logits=t;if(!std::strcmp(name,"ffn_moe_probs"))provider.probs=t;constexpr const char*names[]={"ffn_moe_gate","ffn_moe_up","ffn_moe_swiglu","ffn_moe_down","ffn_moe_weighted","ffn_moe_out"};for(int i=0;i<6;i++)if(!std::strcmp(name,names[i]))stages[i]=t;};
  llm_graph_context ctx(p);auto*sum=ctx.build_moe_ffn(x,router,up,gate,down,nullptr,E,K,LLM_FFN_SILU,false,1.f,LLAMA_EXPERT_GATING_FUNC_TYPE_SOFTMAX,0);ggml_build_forward_expand(result.get_gf(),sum);auto construction=ns(start);auto t=Clock::now();cpu.compute(result.get_gf());auto compute=ns(t);provider.verify();
  if(candidate)check(bind(state,1,provider.ids.data(),provider.gates.data(),static_cast<uint8_t*>(provider.bank[0]->data),LEN[0]*K,static_cast<uint8_t*>(provider.bank[1]->data),LEN[1]*K,static_cast<uint8_t*>(provider.bank[2]->data),LEN[2]*K,static_cast<int32_t*>(provider.slots->data))==1,"post-compute leases");
  check(std::memcmp(router->data,raw,R)==0,"router bytes changed");size_t at=0;
  for(int s=0;s<6;s++){int width=s<3?F:D;auto*tensor=stages[s];check(tensor&&tensor->type==GGML_TYPE_F32&&ggml_nelements(tensor)==width*(s==5?1:K),"stage dimensions");for(int j=0;j<(s==5?1:K);j++)for(int i=0;i<width;i++){float v=ggml_get_f32_nd(tensor,i,j,0,0);check(std::isfinite(v),"nonfinite FFN");out[at++]=v;}}
  check(at==count,"capture count");std::memcpy(out_ids,provider.ids.data(),32);std::memcpy(out_gates,provider.gates.data(),32);std::memcpy(route_bits,provider.route_bits.data(),512);
  metrics[0]=PLAN;metrics[1]=arena();metrics[2]=ggml_used_mem(c);metrics[3]=construction;metrics[4]=provider.route_ns;metrics[5]=provider.read_ns;metrics[6]=provider.bind_ns;metrics[7]=compute;metrics[8]=provider.copied;metrics[9]=cpu.calls;metrics[10]=available();
  PROCESS_MEMORY_COUNTERS_EX mem{};mem.cb=sizeof(mem);if(GetProcessMemoryInfo(GetCurrentProcess(),reinterpret_cast<PROCESS_MEMORY_COUNTERS*>(&mem),sizeof(mem))){metrics[11]=mem.PrivateUsage;metrics[12]=mem.WorkingSetSize;}return 0;
 }catch(const std::exception&e){std::fprintf(stderr,"real MoE fixture: %.200s\n",e.what());return -1;}catch(...){return -2;}
}
