include <../brazo.scad>   // maqueta estética: industrial + tribal (2026-12-06). Abrir: openscad -D 'pieza="i_eje"' estetica.scad
function pua(L,W,b,n=20)=let(c=[for(i=[0:n]) let(t=i/n) [L*t, b*L*t*t]], h=[for(i=[0:n]) let(t=i/n) W/2*pow(1-t,1.1)*(1+.35*sin(180*t))])
  concat([for(i=[0:n]) c[i]+[0,h[i]]],[for(i=[n:-1:0]) c[i]-[0,h[i]]]);
module P(L,W,b=.35){ polygon(pua(L,W,b)); }
function bz(a,c,b,t)=(1-t)*(1-t)*a+2*(1-t)*t*c+t*t*b;
module cuerno(a,c,b,r,n=12){ for(i=[0:n-1]) hull(){ translate(bz(a,c,b,i/n)) sphere(r*pow(1-i/n,.9)+.3,$fn=14); translate(bz(a,c,b,(i+1)/n)) sphere(r*pow(1-(i+1)/n,.9)+.3,$fn=14); } }
// colores: blanco, negro y verde (filamentos A1, A4 y A2). Versión naranja de la referencia: O="#e8692a"; G="#3b4045"; C="#3fd6e6"
O="#f2f2ee"; G="#1d1d1f"; C="#16c25a"; N="#0e0e0e"; B="#16c25a";
// placa con bisel: capas con offset (sin minkowski)
module bisel(h,c){ for(i=[0:3]) translate([0,0,i*h/4]) linear_extrude(h/4+.01) offset(delta=-c*pow(max(0,(i-1))/2,1.6)) children(); }
// ---------- coraza del brazo: cuerpo industrial redondeado + aletas tribales ----------
module silB(){ union(){ hull(){ circle(r=19); translate([L1,0]) circle(r=14); }
    translate([-12,7]) rotate(162) P(34,16,-.5);                     // aleta tribal del hombro
    translate([30,15]) rotate(165) P(26,9,-.6);
    translate([L1+6,9]) rotate(35) P(20,10,.55);                     // garfio del codo
    translate([46,-13]) rotate(-165) P(22,8,.6); } }
module silF(){ union(){ hull(){ circle(r=15); translate([L2,0]) circle(r=11); }
    translate([-4,9]) rotate(115) P(32,14,-.55);                      // rodillera
    translate([34,12]) rotate(165) P(22,8,-.6);
    translate([L2+5,7]) rotate(35) P(16,8,.55); } }
module surcos(L){ for(k=[0:2]) translate([L*(.3+k*.17),-2]) rotate(65) P(13,2.2,.35); }      // grabado tribal
module rejilla(x0,n){ for(i=[0:n-1]) translate([x0+i*4,-9]) square([1.8,7]); }
module coraza(sil,L,h=7){ difference(){ bisel(h,3.2) children(0); translate([0,0,h-1]) linear_extrude(2){ surcos(L); rejilla(L*.42,4); } } }
module tapa(r){ color(G) cylinder(r=r,h=3,$fn=40); color(O) translate([0,0,3]) cylinder(r=r*.72,h=2,$fn=40); color(G) translate([0,0,5]) cylinder(r=r*.3,h=1.5,$fn=24); }
module luces(L){ color(C) for(i=[0:3]) translate([L*.42+i*4+.2,-8.6,0]) cube([1.4,6.2,6.2]); }
module corazaB(){ y=U0+tU; translate([0,y,0]) aY() { color(O) coraza(0,L1) silB(); luces(L1); translate([0,0,7]) tapa(13); translate([L1,0,7]) tapa(10); } }
module corazaF(){ y=F1-tF; translate([0,y,0]) aYn(){ color(O) coraza(0,L2,6) silF(); luces(L2); translate([0,0,6]) tapa(10); translate([L2,0,6]) tapa(8); } }
// ---------- base: faldón con patas tribales ----------
module pata(){ hull(){ translate([0,-9,0]) cube([20,18,14]); translate([28,-6,0]) cube([6,12,4]); }
  translate([30,0,1]) rotate([90,0,0]) linear_extrude(5,center=true) rotate(8) P(26,7,.25); }
module baseC(){ color(G) base(); color(O) for(a=[45:90:359]) rotate(a) translate([58,0,0]) pata();
  color(O) translate([0,0,Zt-9]) difference(){ cylinder(r=66.5,h=7,$fn=120); translate([0,0,-1]) cylinder(r=64.9,h=9,$fn=120); }
  color(C) for(a=[0:30:359]) rotate(a) translate([65.6,-1.5,8]) cube([1.6,3,14]); }
module torretaC(){ color(O) difference(){ torreta(); translate([0,0,tT-.8]) linear_extrude(2) for(a=[0:60:359]) rotate(a) translate([30,0]) rotate(85) P(22,4,.5); }
  color(G) translate([0,0,-3]) difference(){ cylinder(r=rT+1.5,h=3,$fn=120); translate([0,0,-1]) cylinder(r=rT-4,h=5,$fn=120); } }
module vol_pinza(){ lado() for(s=[-1,1]) let(y=s<0?G0-1:G0+anchoP+1) cuerno([46,y,-cubo/2-8],[60,y+s*10,-cubo/2-14],[70,y+s*3,-cubo/2-30],3.6); }
baseC(); color(N) sv(0); color(G) pz(7);
rotate(q[0]) translate([0,0,Zt]){ torretaC(); color(N) sv(1); color(G) pz(6);
  translate([0,0,zh]) rotate([0,-q[1],0]){ color(G) pz(2); corazaB(); color(N) sv(2);
    translate([L1,0,0]) rotate([0,-q[2],0]){ color(G) pz(3); corazaF(); color(N) sv(3);
      translate([L2,0,0]) rotate([0,-q[3],0]){ color(O) pz(4); color(G) vol_pinza(); color(N) sv(4); translate([pv[0],pv[1],0]) rotate(q[4]) color(O) pz(5);
        color(B) translate([TCP,0,0]) cube(cubo,center=true); } } } }
