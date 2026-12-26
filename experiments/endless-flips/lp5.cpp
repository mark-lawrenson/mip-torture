// lp5.cpp SEED COUNT [ONLY]: random LPs with 2 rows and 3 columns, primal simplex from a drawn basis, 0.05 s each. Counts the solves that reach the limit. Link with libhighs.a
#include <cstdio>
#include <random>
#include <cstdlib>
#include "Highs.h"
typedef HighsBasisStatus S;
int main(int argc,char**argv){ std::mt19937 g(atoi(argv[1])); int N=atoi(argv[2]); int only=argc>3?atoi(argv[3]):-1; auto R=[&](int a,int b){return a+(int)(g()%(b-a+1));}; int bad=0;
 for(int t=0;t<N;t++){
  // rows: 7 x0 - 0.01 x1 = a ,  4 x1 + x2 = b
  HighsLp lp; lp.num_col_=3; lp.num_row_=2; long x0=700000000000001L+R(0,99); double c1=R(0,1)?0.01:0.02; int l1=R(0,20),u1=l1+R(1,20); int l2=R(0,90),u2=l2+R(1,20); int k=R(1,4); int side=7*0; (void)side;
  long a=7*x0+R(-6,6); int b=k*R(l1,u1)+R(l2-20,u2+20);
  lp.col_cost_={0,(double)R(-3,3),(double)R(-3,3)}; lp.col_lower_={(double)x0,(double)l1,(double)l2}; lp.col_upper_={(double)x0,(double)u1,(double)u2}; int ty=R(0,2); lp.row_lower_={ty==1?-kHighsInf:(double)a,(double)b}; lp.row_upper_={ty==2?kHighsInf:(double)a,(double)b};
  lp.a_matrix_.start_={0,1,3,4}; lp.a_matrix_.index_={0,0,1,1}; lp.a_matrix_.value_={7,-c1,(double)k,1};
  int st=R(0,3); int m=R(0,7); int sc=R(0,1); int two=R(0,1);
  if(only>=0&&t!=only) continue;
  Highs h; h.setOptionValue("output_flag",false); h.setOptionValue("presolve","off"); h.setOptionValue("solver","simplex"); h.setOptionValue("simplex_strategy",4); h.setOptionValue("primal_feasibility_tolerance",1e-6); h.setOptionValue("time_limit",0.05); if(!sc) h.setOptionValue("simplex_scale_strategy",0);
  h.passModel(lp); HighsBasis B; B.valid=true; B.alien=false; auto s=[&](int i){return m>>i&1?S::kUpper:S::kLower;};
  if(st==1){B.col_status={S::kLower,S::kBasic,S::kBasic};B.row_status={s(0),s(1)};} if(st==2){B.col_status={S::kLower,S::kBasic,s(0)};B.row_status={s(1),S::kBasic};} if(st==3){B.col_status={S::kLower,S::kBasic,s(0)};B.row_status={S::kBasic,s(1)};}
  if(st) h.setBasis(B); h.run(); if(two&&h.getModelStatus()!=HighsModelStatus::kTimeLimit){h.setOptionValue("dual_feasibility_tolerance",1e-10);h.run();}
  if(h.getModelStatus()==HighsModelStatus::kTimeLimit){bad++; if(bad<4||only>=0) printf("TIME t %d x0 %ld c1 %g k %d x1 [%d %d] x2 [%d %d] a %ld type %d b %d cost %g %g start %d m %d scale %d two %d\n",t,x0,c1,k,l1,u1,l2,u2,a,ty,b,lp.col_cost_[1],lp.col_cost_[2],st,m,sc,two);}
  else if(only>=0) printf("%s\n",h.modelStatusToString(h.getModelStatus()).c_str());
 } printf("%d of %d hang\n",bad,N);}
