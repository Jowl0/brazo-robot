#include <mujoco/mujoco.h>
#include <stdio.h>
mjModel* b_modelo(const char* f){ char e[500]=""; mjModel* m=mj_loadXML(f,0,e,500); if(!m) fprintf(stderr,"%s\n",e); return m; }
mjData* b_datos(const mjModel* m){ return mj_makeData(m); }
void b_borra(mjData* d){ mj_deleteData(d); }
void b_paso(const mjModel* m, mjData* d){ mj_step(m,d); }
void b_adelante(const mjModel* m, mjData* d){ mj_forward(m,d); }
double* b_qpos(mjData* d){ return d->qpos; }
double* b_qvel(mjData* d){ return d->qvel; }
double b_boton(mjData* d){ return d->sensordata[0]; }
double* b_fuerza(mjData* d){ return d->qfrc_applied; }
double b_choque(const mjModel* m, mjData* d){ int c=m->nbody-1; double p=0;
  for(int i=0;i<d->ncon;i++){ mjContact* k=d->contact+i; if(m->geom_bodyid[k->geom[0]]==c||m->geom_bodyid[k->geom[1]]==c) continue; if(-k->dist>p) p=-k->dist; } return p; }
