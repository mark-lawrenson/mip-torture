// lp7.cpp SEED COUNT [ONLY]: random LPs of 2 to 9 rows, some columns near 1e13 to 1e16, with a planted feasible point, primal simplex from a random basis. Counts the solves that reach 0.5 s and the false "Infeasible"
#include <cstdio>
#include <cstdlib>
#include <cmath>
#include <random>
#include "Highs.h"
typedef HighsBasisStatus S;
int main(int argc,char**argv){ int N=atoi(argv[2]),only=argc>3?atoi(argv[3]):-1; int hang=0,finf=0,opt=0,unk=0,unb=0;
 for(int t=0;t<N;t++){ if(only>=0&&t!=only) continue; std::mt19937 g(atoi(argv[1])*1000003u+t); auto R=[&](int a,int b){return a+(int)(g()%(unsigned)(b-a+1));};
  int m=R(2,9),n=m+R(1,6); HighsLp lp; lp.num_col_=n; lp.num_row_=m; std::vector<long> v(n); std::vector<char> big(n);
  static const long P[]={10000000000000L,100000000000000L,700000000000000L,1000000000000000L,5000000000000000L};
  for(int j=0;j<n;j++){ big[j]=R(0,3)==0; if(big[j]){v[j]=P[R(0,4)]+R(0,99); int w=R(0,2); lp.col_lower_.push_back((double)(v[j]-(w?R(0,3):0))); lp.col_upper_.push_back((double)(v[j]+(w?R(0,3):0)));}
   else {v[j]=R(-20,60); lp.col_lower_.push_back(v[j]-R(0,40)); lp.col_upper_.push_back(v[j]+R(0,40));} lp.col_cost_.push_back(R(0,1)?R(-5,5):0); }
  std::vector<__int128> act(m,0); lp.a_matrix_.start_={0}; std::vector<std::vector<std::pair<int,int>>> C(n); // coefficients in 1/1000
  for(int i=0;i<m;i++){ int k=R(2,4); std::vector<char> u(n,0); for(int q=0;q<k;q++){int j=R(0,n-1); if(u[j])continue; u[j]=1; int a; if(big[j]) a=1000*R(1,9)*(R(0,1)?1:-1); else {static const int D[]={7,10,20,100,125,300,1000,2000,3000,4000,5000}; a=D[R(0,10)]*(R(0,1)?1:-1);} C[j].push_back({i,a}); act[i]+=(__int128)a*v[j]; } }
  for(int j=0;j<n;j++){for(auto&c:C[j]){lp.a_matrix_.index_.push_back(c.first);lp.a_matrix_.value_.push_back(c.second/1000.0);} lp.a_matrix_.start_.push_back((int)lp.a_matrix_.index_.size());}
  for(int i=0;i<m;i++){ __int128 a=act[i]; double d=(double)a/1000.0; double lo=d,hi=d; while((__int128)std::floor(lo)*1000>a||((__int128)(lo*1000.0))>a) lo=std::nextafter(lo,-kHighsInf); while(((__int128)(hi*1000.0))<a) hi=std::nextafter(hi,kHighsInf);
   if(std::fabs(d)>1e12){lo=std::nextafter(lo,-kHighsInf);hi=std::nextafter(hi,kHighsInf); if(a%1000==0&&std::fabs(d)<9e15) lo=hi=(double)(long)(a/1000);} int ty=R(0,4); if(ty==1)lo-=R(0,30); if(ty==2)hi+=R(0,30); if(ty==3)lo=-kHighsInf; if(ty==4)hi=kHighsInf; lp.row_lower_.push_back(lo); lp.row_upper_.push_back(hi); }
  Highs h; h.setOptionValue("output_flag",false); h.setOptionValue("presolve","off"); h.setOptionValue("solver","simplex"); h.setOptionValue("simplex_strategy",4); h.setOptionValue("threads",1); h.setOptionValue("time_limit",0.5); h.setOptionValue("primal_feasibility_tolerance",R(0,1)?1e-6:1e-7); h.setOptionValue("random_seed",R(0,50)); if(R(0,2)==0)h.setOptionValue("simplex_scale_strategy",0); if(R(0,1))h.setOptionValue("primal_simplex_bound_perturbation_multiplier",0.0);
  h.passModel(lp); int st=R(0,3); if(st){ HighsBasis B; B.valid=true; B.alien=true; std::vector<S> s(n+m); for(auto&x:s) x=R(0,1)?S::kUpper:S::kLower; for(int q=0;q<m;){int j=R(0,n+m-1); if(s[j]!=S::kBasic){s[j]=S::kBasic;q++;}} B.col_status.assign(s.begin(),s.begin()+n); B.row_status.assign(s.begin()+n,s.end()); h.setBasis(B);}
  if(only>=0){h.setOptionValue("time_limit",3.0); h.writeModel("/tmp/lp7.mps");} h.run(); auto x=h.getModelStatus();
  if(getenv("ALL")) printf("S %d %s obj %.12g it %d pinf %g dinf %g\n",t,h.modelStatusToString(x).c_str(),h.getInfo().objective_function_value,(int)h.getInfo().simplex_iteration_count,h.getInfo().max_primal_infeasibility,h.getInfo().max_dual_infeasibility);
  if(x==HighsModelStatus::kTimeLimit){hang++; printf("HANG m %d n %d st %d t %d it %d\n",m,n,st,t,(int)h.getInfo().simplex_iteration_count);} else if(x==HighsModelStatus::kInfeasible){finf++; printf("INFEASIBLE t %d\n",t);} else if(x==HighsModelStatus::kOptimal)opt++; else if(x==HighsModelStatus::kUnbounded)unb++; else unk++; }
 printf("seed %s of %d: hang %d infeasible %d optimal %d unbounded %d other %d\n",argv[1],N,hang,finf,opt,unb,unk);}
