// Brazo de 4 ejes + pinza. Medidas en mm.
// Uso: openscad -D 'pieza="base"' -o stl/base.stl brazo.scad
// Ejes: x = a lo largo del eslabón, y = eje de giro de las juntas, z = arriba.
pieza = "ensamble";   // base torreta brazo antebrazo pinza dedo cama cubo probeta | ensamble | g0..g6
q = [0, 60, -75, -75, 0];  // base, hombro, codo, muñeca, apertura de la pinza (grados)

/* ---------- Medidas que conviene verificar con calibrador ---------- */
cubo = 30;
// MG996R: largo, ancho, eje al borde, largo con orejas, grosor de oreja,
// altura de la cara superior de la oreja, tapa de la caja, cara externa del horn
Sl=40.9; Sw=20; Se=10.2; So=54.5; St=2.5; Ss=29.3; Sc=37; Sh=45; Sax=49.5; Saz=10;
// MG90S, mismo orden
Ml=22.8; Mw=12.4; Me=6; Mo=32.2; Mt=2.5; Ms=18.4; Mc=22.7; Mh=30.5; Max=28;
// Horns incluidos: disco del MG996R; doble y sencillo del MG90S
Hd=21; Hr=[5.5,8.5];           // diámetro del disco y radio de sus agujeros
hL=16.5; hW=6.8; hP=4.6;       // brazo del horn micro: largo desde el eje, ancho en centro y punta
reg=1.2;                       // hundimiento del horn en la pieza
// Microswitch KW12 (20 x 10 x 6.4)
Kl=20.4; Kh=10.3; Kw=6.8; Kag=9.5;
j=0.3;                         // holgura

/* ---------- Geometría del brazo ---------- */
L1=100; L2=100; piso=4;
meta=[150,-30];                // centro de la marca, en mm desde el eje de la base
TCP=64;                        // muñeca -> centro del cubo
pv=[30,22];                    // pivote del dedo móvil en la pinza (x,z)
tU=6; tF=5; tG=4; tD=4.5;
anchoP = Mh-Ms-reg+tD;         // ancho de los dedos en y
G0 = -anchoP/2;                // así el cubo queda en el plano y=0
F1 = G0+tG+(Mh-Ms-reg);        // cara +y del antebrazo
U1 = F1+(Sh-Ss-reg);           // cara +y del brazo
U0 = U1-tU;
P0 = U0-(Sh-Ss-reg);           // cara de los postes del hombro
Zt = piso+Sh-reg;              // cara inferior de la torreta
tT=6; zh=tT+18;                // hombro sobre Zt
Hs = Zt+zh;
$fn=48;

/* ---------- Servos (eje en el origen, cuerpo hacia +x, flecha +z) ---------- */
module servoG(){ translate([-Se,-Sw/2,0]) cube([Sl,Sw,Sc]);
  translate([Sl/2-Se-So/2,-Sw/2,Ss-St]) cube([So,Sw,St]); cylinder(d=13,h=Sc+2); }
module servoM(){ translate([-Me,-Mw/2,0]) cube([Ml,Mw,Mc]);
  translate([Ml/2-Me-Mo/2,-Mw/2,Ms-Mt]) cube([Mo,Mw,Mt]); cylinder(d=11.5,h=Mc+4); }
// cortes: plano z=0 = cara donde apoya la oreja
module corteG(t,d=3.3){ translate([-Se-j,-Sw/2-j,-1]) cube([Sl+2*j,Sw+2*j,t+2]);
  for(a=[-1,1],b=[-1,1]) translate([Sl/2-Se+a*Sax/2,b*Saz/2,-1]) cylinder(d=d,h=t+2); }
module corteM(t,d=1.8){ translate([-Me-j,-Mw/2-j,-1]) cube([Ml+2*j,Mw+2*j,t+2]);
  for(a=[-1,1]) translate([Ml/2-Me+a*Max/2,0,-1]) cylinder(d=d,h=t+2); }
// horns: z=0 = cara de la pieza que mira al servo, material hacia +z
module hornG(t){ translate([0,0,-1]) cylinder(d=Hd+2*j,h=reg+1); translate([0,0,-1]) cylinder(d=8,h=t+2);
  for(a=[0:90:270]) rotate(a) hull() for(r=Hr) translate([r,0,-1]) cylinder(d=2.3,h=t+2,$fn=20); }
module hornM(t,doble){ for(a=doble?[0,180]:[0]) rotate(a){
    hull(){ translate([0,0,-1]) cylinder(d=hW+2*j,h=reg+1); translate([hL-hP/2,0,-1]) cylinder(d=hP+2*j,h=reg+1); }
    hull() for(r=[7,13]) translate([r,0,-1]) cylinder(d=1.7,h=t+2,$fn=16); }
  translate([0,0,-1]) cylinder(d=5.5,h=t+2); }
module aY(){ rotate([-90,0,0]) children(); }   // z -> +y
module aYn(){ rotate([90,0,0]) children(); }   // z -> -y
module amarre(){ for(s=[-1,1]) translate([0,s*3.5,0]) cube([4,2,40],center=true); }

/* ---------- Piezas ---------- */
module base(){
  difference(){
    union(){
      hull() for(a=[-1,1],b=[-1,1]) translate([a*52,b*52,0]) cylinder(r=8,h=piso);
      cylinder(r=48,h=Zt-0.3,$fn=96);
    }
    translate([0,0,piso]) cylinder(r=42.5,h=99,$fn=96);
    for(a=[-1,1],b=[-1,1]) translate([a*52,b*52,-1]) cylinder(d=4.5,h=20);
    translate([0,45,piso+6]) cube([18,20,12],center=true);       // salida de cables
  }
  rotate(180) for(a=[-1,1],b=[-1,1]) difference(){
    x0 = a<0 ? -Se-j-7.5 : Sl-Se+j;
    translate([x0, b<0?-12:2.5, piso-0.1]) cube([7.5,9.5,Ss-St+0.1]);
    translate([Sl/2-Se+a*Sax/2,b*Saz/2,piso+8]) cylinder(d=2.6,h=40);
  }
}
module torreta(){ // z=0 en Zt
  difference(){
    cylinder(r=48,h=tT,$fn=96);
    hornG(tT);
    translate([33,0,-1]) cylinder(d=13,h=20);                    // paso de cables
  }
  difference(){
    for(e=[[-Sl+Se-j-11,11],[Se+j,11]]) translate([e[0],P0,tT-0.1]) cube([e[1],6,27.1]);
    translate([0,P0,zh]) aY() rotate(180) corteG(6);
  }
  for(x=[-Sl+Se-j-11,Se+j+11-3]) translate([x,P0+0.1,tT-0.1]) rotate([90,0,90])
    linear_extrude(3) polygon([[0,0],[-24,0],[-24,3],[0,27]]);
}
module brazo(){ // origen en el hombro
  difference(){
    translate([0,U0,0]) aY() linear_extrude(tU) hull(){ circle(r=16); translate([L1+Se+8,0]) square([6,32],center=true); }
    translate([0,U0,0]) aY() hornG(tU);
    translate([L1,U1,0]) aYn() rotate(180) corteG(tU);
    translate([30,U0,0]) aY() amarre();
    translate([50,U0,0]) aY() amarre();
  }
}
module antebrazo(){ // origen en el codo
  difference(){
    translate([0,F1,0]) aYn() linear_extrude(tF) hull(){ circle(r=14); translate([L2+4,0]) square([17,20],center=true); }
    translate([0,F1,0]) aYn() hornG(tF);
    translate([L2,F1,0]) aYn() rotate(180) corteM(tF);
    for(x=[30,55]) translate([x,F1,0]) aYn() amarre();
  }
}
module pinza(){ // origen en la muñeca, x hacia la punta, dedo fijo en z negativa
  zi=-cubo/2; g=15.5; tip=TCP+8;
  difference(){
    union(){
      translate([0,G0+tG,0]) aYn() linear_extrude(tG) scale([1,1]) mirror([0,0]) union(){
        hull(){ translate([0,-13]) circle(r=8); translate([0,13]) circle(r=8); translate([30,-14]) circle(r=10); translate([30,20]) circle(r=10); }
        hull(){ translate([30,22]) circle(r=13.8); translate([30,0]) circle(r=10); }
        hull(){ translate([24,zi-g/2]) circle(r=g/2); translate([45,zi-g]) square([2,g]); }
      }
      translate([40,G0,zi-g]) cube([tip-40,anchoP,g]);           // dedo fijo
    }
    translate([0,G0+tG,0]) aYn() rotate(90) hornM(tG,true);
    translate([pv[0],G0,pv[1]]) aY() rotate(90) corteM(tG);
    // microswitch: entra por detrás, la palanca asoma hacia el cubo
    yk=G0+(anchoP-Kw)/2; xk=tip-3-Kl;
    translate([xk,yk,zi-g-1]) cube([Kl,Kw,g-2+1]);
    translate([xk+0.8,yk+1,zi-3]) cube([Kl-1.6,Kw-2,4]);
    for(a=[-1,1]) translate([xk+Kl/2+a*Kag/2,G0-1,zi-2-Kh+2.9]) aY() cylinder(d=2.2,h=anchoP+2,$fn=20);
    translate([12,G0+tG,-12]) aYn() cylinder(d=4,h=9,center=true);
  }
}
module dedo(){ // origen en su pivote, dibujado cerrado sobre el cubo
  z1=cubo/2-pv[1]; x0=TCP-cubo/2+1-pv[0]; x1=TCP+8-pv[0]; y0=G0+anchoP-tD;
  difference(){
    union(){
      translate([0,y0,0]) aY() linear_extrude(tD) hull(){ circle(r=8); translate([x0+4,-z1-2.5]) circle(r=7); }
      translate([0,y0,0]) aY() linear_extrude(tD) translate([x0,-z1-5]) square([x1-x0,5]);
      translate([x0,G0,z1]) cube([x1-x0,anchoP,5]);
    }
    translate([0,y0,0]) aY() hornM(tD,false);
    translate([x0-20,G0-1,z1-20]) cube([60,anchoP+2,20]);         // cara plana contra el cubo
    for(x=[x0+4:4:x1-2]) translate([x,G0-1,z1]) aY() cylinder(d=1,h=anchoP+2,$fn=12); // agarre
  }
  // la zona del horn queda fuera del corte plano
  difference(){
    translate([0,y0,0]) aY() linear_extrude(tD) hull(){ circle(r=8); translate([15,0]) circle(r=5.5); }
    translate([0,y0,0]) aY() hornM(tD,false);
  }
}
module cama(){ // va pegada al frente de la base; origen en el eje del brazo, la marca es donde se deja el cubo
  difference(){
    translate([65,-87.5,0]) cube([130,175,3]);
    translate([meta[0],meta[1],2.2]) difference(){ translate([-25,-25,0]) cube([50,50,2]); translate([-23,-23,-1]) cube([46,46,4]); }
    for(x=[81,179],y=[-71.5,71.5]) translate([x-14,y-14,2.4]) cube([28,28,2]);  // marcadores ArUco
  }
}
module cubo_p(){ cube(cubo); }   // imprimir con 5 % de relleno: unos 10 g
module probeta(){ // imprimir primero: prueba horns, oreja y microswitch
  difference(){ translate([-15,-15,0]) cube([100,30,4]);
    translate([0,0,4]) mirror([0,0,1]) hornG(4);
    translate([33,0,4]) mirror([0,0,1]) rotate(90) scale([0.8,1,1]) hornM(4,false);
    translate([52,0,0]) corteM(4); }
}

/* ---------- Grupos móviles con sus servos ---------- */
module g0(){ base(); translate([0,0,piso]) rotate(180) servoG(); }
module g1(){ torreta(); translate([0,P0-Ss,zh]) aY() rotate(180) servoG(); }
module g2(){ brazo(); translate([L1,U1+Ss,0]) aYn() rotate(180) servoG(); }
module g3(){ antebrazo(); translate([L2,F1+Ms,0]) aYn() rotate(180) servoM(); }
module g4(){ pinza(); translate([pv[0],G0-Ms,pv[1]]) aY() rotate(90) servoM(); }
module g5(){ dedo(); }
module g6(){ translate([TCP,0,0]) cube(cubo,center=true); }

module ensamble(){
  color("#777") g0();
  rotate(q[0]) translate([0,0,Zt]){ color("#bbb") g1();
    translate([0,0,zh]) rotate([0,-q[1],0]){ color("#eee") g2();
      translate([L1,0,0]) rotate([0,-q[2],0]){ color("#999") g3();
        translate([L2,0,0]) rotate([0,-q[3],0]){ color("#ddd") g4();
          translate([pv[0],0,pv[1]]) rotate([0,-q[4],0]) color("#555") g5();
          if(q[4]==0) color("#d33") g6(); } } } }
  color("#888") cama();
}
if(pieza=="base") base();
else if(pieza=="torreta") torreta();
else if(pieza=="brazo") translate([0,0,U1]) rotate([-90,0,0]) brazo();
else if(pieza=="antebrazo") translate([0,0,-(F1-tF)]) rotate([90,0,0]) antebrazo();
else if(pieza=="pinza") translate([0,0,-G0]) rotate([90,0,0]) pinza();
else if(pieza=="dedo") translate([0,0,G0+anchoP]) rotate([-90,0,0]) dedo();
else if(pieza=="cama") cama();
else if(pieza=="cubo") cubo_p();
else if(pieza=="probeta") probeta();
else if(pieza=="g0") g0(); else if(pieza=="g1") g1(); else if(pieza=="g2") g2();
else if(pieza=="g3") g3(); else if(pieza=="g4") g4(); else if(pieza=="g5") g5(); else if(pieza=="g6") g6();
// iN: lo que se encima entre la pieza y su servo (debe salir vacío)
else if(pieza=="i0") intersection(){ base(); translate([0,0,piso+.01]) rotate(180) servoG(); }
else if(pieza=="i1") intersection(){ torreta(); translate([0,P0-Ss-.01,zh]) aY() rotate(180) servoG(); }
else if(pieza=="i2") intersection(){ brazo(); translate([L1,U1+Ss+.01,0]) aYn() rotate(180) servoG(); }
else if(pieza=="i3") intersection(){ antebrazo(); translate([L2,F1+Ms+.01,0]) aYn() rotate(180) servoM(); }
else if(pieza=="i4") intersection(){ pinza(); translate([pv[0],G0-Ms-.01,pv[1]]) aY() rotate(90) servoM(); }
// pN y sN: pieza y servo sueltos, en el marco de su eslabón (para el visor)
else if(pieza=="p0") base(); else if(pieza=="p1") torreta(); else if(pieza=="p2") brazo();
else if(pieza=="p3") antebrazo(); else if(pieza=="p4") pinza(); else if(pieza=="p5") dedo();
else if(pieza=="s0") translate([0,0,piso]) rotate(180) servoG();
else if(pieza=="s1") translate([0,P0-Ss,zh]) aY() rotate(180) servoG();
else if(pieza=="s2") translate([L1,U1+Ss,0]) aYn() rotate(180) servoG();
else if(pieza=="s3") translate([L2,F1+Ms,0]) aYn() rotate(180) servoM();
else if(pieza=="s4") translate([pv[0],G0-Ms,pv[1]]) aY() rotate(90) servoM();
else if(pieza=="vista") { pinza(); translate([pv[0],0,pv[1]]) rotate([0,-40,0]) color("#555") dedo(); }
else ensamble();
echo(medidas=[Zt,Hs,L1,L2,TCP,pv[0],pv[1],U0,F1,G0,P0]);
