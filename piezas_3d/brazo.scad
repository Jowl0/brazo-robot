// Brazo de 4 ejes + pinza. Medidas en mm.
// Uso: openscad -D 'pieza="base"' -o stl/base.stl brazo.scad
// Ejes: x = a lo largo del eslabón, y = eje de giro de las juntas, z = arriba.
pieza = "ensamble";   // nombre de una pieza | ensamble | gN grupo | pN pieza | sN servo | iN interferencia
q = [0, 62, -95, -57, 0];  // base, hombro, codo, muñeca, apertura de la pinza (grados)

/* ---------- Medidas que conviene verificar con calibrador ---------- */
cubo = 30;
// MG996R: largo, ancho, eje al borde, largo con orejas, grosor de oreja,
// altura de la cara superior de la oreja, tapa de la caja, cara externa del horn
Sl=40.9; Sw=20; Se=10.2; So=54.2; St=2.5; Ss=32.5; Sc=37; Sh=45; Sax=48.5; Saz=10;   // hoja del vendedor (2026-12-05): orejas 54.2, agujeros a 48.5 x 10   // 2026-12-07: Ss 29.3 → 32.5: el usuario midió 30 mm de la base a la cara de apoyo de las orejas (la primera medida, 28, se quedó corta). VALIDADO con la prueba de postes 29/30/31: ganó 30; altura total con el eje ~45 (Sh)
// MG90S, mismo orden
Ml=23; Mw=11.6; Me=6; Mo=32.2; Mt=2.5; Ms=18.4; Mc=22.7; Mh=30.5; Max=28;
// Horns incluidos: disco del MG996R; doble y sencillo del MG90S
Hd=20.2; Hr=[5.5,8.5]; HcG=10.5; HcM=7.6;   // disco, radio de sus agujeros y paso del cubo central (2026-12-05: el cubo no entraba en 8 y 5.5)
hL=18.6; hW=6.8; hP=4.6;       // brazo del horn micro: largo desde el eje, ancho en centro y punta
reg=1.2;                       // hundimiento del horn en la pieza
// Microswitch KW12 (20 x 10 x 6.4)
Kl=24.3; Kh=10.3; Kw=6.8; Kag=9.5;   // KW11-3Z 20x10x6; 2026-12-06: 2 autorroscantes del MG996R cruzan el switch (no roscan en él) y roscan en la pared de enfrente; 2026-12-06: el switch no entraba, +0.4 en largo y ancho; +0.5 de largo porque la pestaña sobresalía; +3 más (pedido del usuario); el switch va pegado atrás (tornillos a 10.2 del fondo) y el espacio libre queda del lado de la rueda, que chocaba
j=0.3;                         // holgura

/* ---------- Geometría del brazo ---------- */
L1=90; L2=90; piso=4;
TCP=64;                        // muñeca -> centro del cubo
pv=[30,22];                    // pivote del dedo móvil en la pinza
tU=5; tF=5; tG=4; tD=4.5; tW=4.5;
hm=Mh-Ms-reg;                  // separación entre placas con un MG90S
anchoP = hm+tD; G0=-anchoP/2;
W1=-8;                         // cara de la pinza que toca el horn de la muñeca
F1=W1+hm; U1=F1+hm; U0=U1-tU; P0=U0-(Sh-Ss-reg);
// Giro de 360°: servo de 180° con engranes 31:15 (372°)
md=1.5; zs=31; zt=15; he=25;  // módulo, dientes del servo y del eje, ángulo de la espina
fase=0; ce=md*(zs+zt)/2;
Ze=piso+Sh-reg;                // cara inferior de los engranes
Zt=Ze+8+6.2;                   // cara inferior de la torreta
tT=4; zh=tT+18; Hs=Zt+zh; rT=64;
// Arena: 8 sectores sobre uniones que dejan pasar los cables por debajo
za=6; ps=2; ri=88; ro=187; hp=38; ns=8; rm=167; rmeta=125;
$fn=48;

/* ---------- Servos (eje en el origen, cuerpo hacia +x, flecha +z) ---------- */
module servoG(){ translate([-Se,-Sw/2,0]) cube([Sl,Sw,Sc]);
  translate([Sl/2-Se-So/2,-Sw/2,Ss-St]) cube([So,Sw,St]); cylinder(d=13,h=Sc+2); }
module servoM(){ translate([-Me,-Mw/2,0]) cube([Ml,Mw,Mc]);
  translate([Ml/2-Me-Mo/2,-Mw/2,Ms-Mt]) cube([Mo,Mw,Mt]); cylinder(d=11.5,h=Mc+4); }
// ===== TORNILLOS: únicos diámetros permitidos para agujeros de tornillo =====
// Regla (2026-12-07): ningún agujero de tornillo lleva un número suelto. Todos usan estas constantes,
// y impresion/revisa_tornillos.py (corre solo en cama.py) rechaza cualquier número suelto.
// Estado: VALIDADO = probado con tornillo real en pieza impresa.
d_G   = 2.2;  // autorroscante del MG996R, agujero vertical            VALIDADO probeta 6 (2026-12-06)
d_Gh  = 2.2;  // ídem, agujero horizontal: hexágono $fn=6 punta arriba   SIN VALIDAR (prueba de la torre)
d_SW  = 2.0;  // piloto del switch, hexágono $fn=6                      VALIDADO prueba switch 7 (2026-12-07)
d_HG  = 2.3;  // ranuras del horn del MG996R                            VALIDADO probeta (disco «in-sacable»)
d_M   = 1.8;  // autorroscante del MG90S (orejas y horn)                VALIDADO probeta 5 (2026-12-05)
d_M3  = 2.6;  // M3 que rosca en plástico                               SIN VALIDAR
p_G   = 2.8;  // paso libre del tornillo del MG996R
p_T   = 3.4;  // paso libre torreta → eje
// cortes: plano z=0 = cara donde apoya la oreja
module corteG(t,d=d_G){   // d: autorroscantes que trae el MG996R (2026-12-05: 3.3 quedó grande)
 translate([-Se-j,-Sw/2-j,-1]) cube([Sl+2*j,Sw+2*j,t+2]);
  for(a=[-1,1],b=[-1,1]) translate([Sl/2-Se+a*Sax/2,b*Saz/2,-1]) cylinder(d=d,h=t+2); }
module corteM(t,d=d_M){ translate([-Me-j,-Mw/2-j,-1]) cube([Ml+2*j,Mw+2*j,t+2]);
  for(a=[-1,1]) translate([Ml/2-Me+a*Max/2,0,-1]) cylinder(d=d,h=t+2); }
// horns: z=0 = cara de la pieza que mira al servo, material hacia +z
module hornG(t){ translate([0,0,-1]) cylinder(d=Hd+2*j,h=reg+1); translate([0,0,-1]) cylinder(d=HcG,h=t+2);
  for(a=[0:90:270]) rotate(a) hull() for(r=Hr) translate([r,0,-1]) cylinder(d=d_HG,h=t+2,$fn=20); }
module hornM(t,doble){ for(a=doble?[0,180]:[0]) rotate(a){
    hull(){ translate([0,0,-1]) cylinder(d=hW+2*j,h=reg+1); translate([hL-hP/2,0,-1]) cylinder(d=hP+2*j,h=reg+1); }
    hull() for(r=[7,13]) translate([r,0,-1]) cylinder(d=d_M,h=t+2,$fn=16); }   // mismo autorroscante que las orejas del MG90S
  translate([0,0,-1]) cylinder(d=HcM,h=t+2); }
module aY(){ rotate([-90,0,0]) children(); }   // z -> +y
module aYn(){ rotate([90,0,0]) children(); }   // z -> -y
module amarre(){ for(s=[-1,1]) translate([0,s*3.5,0]) cube([4,2,40],center=true); }

/* ---------- Piezas ---------- */
function inv(rb,t)=[rb*(cos(t)+t*PI/180*sin(t)), rb*(sin(t)-t*PI/180*cos(t))];
function giro(p,a)=[p[0]*cos(a)-p[1]*sin(a), p[0]*sin(a)+p[1]*cos(a)];
module diente2d(z,bl=0.1){ rp=md*z/2; rb=rp*cos(20); ra=rp+md; rr=rp-1.25*md;
  th=90/z-bl/2/rp*180/PI; h=th+tan(20)*180/PI-20; r0=max(rb,rr);
  f=[for(i=[0:8]) let(r=r0+(ra-r0)*i/8) giro(inv(rb,sqrt(pow(r/rb,2)-1)*180/PI),-h)];
  circle(r=rr,$fn=96);
  for(k=[0:z-1]) rotate(k*360/z) polygon(concat([giro([rr-1,0],-h)],f,[for(i=[8:-1:0]) [f[i][0],-f[i][1]]],[giro([rr-1,0],h)])); }
module espina(z,h,mano){ tw=mano*h/2*tan(he)/(md*z/2)*180/PI;   // dientes en V
  linear_extrude(h/2,twist=-tw,slices=10) diente2d(z);
  translate([0,0,h/2]) rotate(tw) linear_extrude(h/2,twist=tw,slices=10) diente2d(z); }
module llave2d(){ translate([63,-4]) square([10,8]); translate([72,-7]) square([5,14]); }   // engancha la base del brazo con la arena
// 2026-12-07: aligerado de la base (pedido: ahorrar filamento sin tocar lo estructural). Ventanas con punta de 45° (sin soportes) donde la pared no lleva nada, y huecos en el piso lejos del servo, del poste y de los cables.
module ventana_base(a){ rotate(a) translate([58,0,0]) rotate([90,0,90]) linear_extrude(10) polygon([[-15,piso+8],[15,piso+8],[15,za+hp-17],[0,za+hp-2],[-15,za+hp-17]]); }   // la punta queda 2 mm bajo el borde de la rampa de la arena (za+hp=44): no se ven
module aligera_base(){
  for(a=[45,135,225,270,315]) ventana_base(a);
  for(m=[0,1]) mirror([0,m,0]) translate([0,0,-1]) linear_extrude(piso+2) offset(r=3) offset(delta=-3) intersection(){
    difference(){ circle(r=57); circle(r=23); }
    polygon([[0,0],[80*cos(80),80*sin(80)],[80*cos(120),80*sin(120)],[80*cos(165),80*sin(165)]]); } }
Pw=9.5; Pg=2.5;   // postes de las orejas del MG996R: ancho (antes 7.5, crece hacia afuera) y medio hueco entre los dos de cada oreja (2026-12-07). VALIDADO en la prueba de postes
module base(){
  for(a=[67.5:90:359]) rotate(a) linear_extrude(3) difference(){ llave2d(); circle(r=63.5); }
  difference(){
    union(){ difference(){ cylinder(r=64.8,h=Zt-1,$fn=120); translate([0,0,piso]) cylinder(r=62.6,h=99,$fn=120); }
      cylinder(r=17,h=Ze-2);
      translate([54,-10,22]) rotate([0,90,0]) cylinder(d=10,h=9.5);
      intersection(){ cylinder(r=63,h=99); translate([ce,0,0]) rotate(-90) for(a=[-1,1],b=[-1,1]) difference(){
        translate([a<0?-Se-j-Pw:Sl-Se+j, b<0?-12:Pg, piso-0.1]) cube([Pw,12-Pg,Ss-St+0.1]);   // crecen hacia afuera: no invaden el cuerpo del servo
        translate([Sl/2-Se+a*Sax/2,b*Saz/2,piso+8]) cylinder(d=d_G,h=40); } } }   // 2026-12-07: 2.6 → 2.2 (medida validada en la probeta 6)
    translate([0,0,17.9]) cylinder(r=13.25,h=99);                      // buje (validado 2026-12-06: el eje entra y gira suelto): el eje descansa en el escalón
    translate([0,0,piso]) cylinder(r=13.25,h=7.3); translate([0,0,11.2]) cylinder(r1=13.25,r2=9.5,h=3.8); translate([0,0,14.9]) cylinder(r=9.5,h=9);
    translate([-13,0,piso+5.5]) cube([20,15,11],center=true);          // cables: del eje al interior
    translate([-62,0,piso+5]) cube([12,24,10],center=true);            // cables: salida bajo la arena
    translate([0,0,30]) rotate([0,90,90]) cylinder(d=d_M3,h=20,$fn=6);        // M3 que retiene el eje
    translate([0,50,30]) rotate([0,90,90]) cylinder(d=9.5,h=20);
    aligera_base();       // acceso del desarmador (2026-12-06: 7 → 9.5, por si no entra)
    translate([50,-10,22]) rotate([0,90,0]) cylinder(d=d_Gh,h=20,$fn=6); translate([61,-10,22]) rotate([0,90,0]) cylinder(d=7,h=20);   // no-tornillo: hueco de la cabeza        // tornillo que acerca el servo y quita el juego
  }
}
module eje(){ // z=0 en Zt, cuelga hacia abajo; los cables pasan por dentro
  difference(){
    union(){ translate([0,0,-5]) cylinder(r=25,h=5);
      translate([0,0,-14.2]) espina(zt,8,1); translate([0,0,-6.21]) linear_extrude(1.4) diente2d(zt);
      translate([0,0,18-Zt]) cylinder(r=13,h=Ze-3.7-18); translate([0,0,Ze-3.71-Zt]) cylinder(r1=13,r2=9.3,h=3.72); }
    translate([0,0,-99]) cylinder(r=7,h=200);
    translate([0,0,30-Zt]) rotate_extrude() translate([11,-2]) polygon([[0,0],[3,-2],[3,6],[0,4]]);
    for(a=[45:90:359]) rotate(a) translate([20.8,0,-4.6]) cylinder(d=d_G,h=9);   // 2026-12-07: 2.6 → 2.2, autorroscante como el del MG996R
  }
}
module engrane(){ // va sobre el disco del servo de la base
  difference(){ espina(zs,8,-1); hornG(8);
    for(a=[0:90:270]) rotate(a) hull() for(r=Hr) translate([r,0,4.8]) cylinder(d=4.8,h=9,$fn=20); }
}
module aligera_torreta2d(){ offset(r=3) offset(delta=-3) difference(){
  difference(){ circle(r=58); circle(r=27); }
  translate([-53,-43]) square([84,50]);                         // servo del hombro, escuadras y tornillos
  for(a=[0:45:359]) rotate(a+22.5) translate([0,-3]) square([70,6]); } }   // rayos
module torreta(){ // z=0 en Zt
  difference(){ cylinder(r=rT,h=tT,$fn=120); translate([0,0,-1]) cylinder(r=7,h=9); translate([0,0,tT-3]) cylinder(r1=7,r2=10.1,h=3.1);
    for(a=[45:90:359]) rotate(a) translate([20.8,0,-1]) cylinder(d=p_T,h=9);
    translate([0,0,-1]) linear_extrude(tT+2) aligera_torreta2d(); }   // 2026-12-07: aligerada fuera de la zona del servo y sus escuadras
  difference(){
    for(x=[-Sl+Se-j-11,Se+j]) translate([x,P0,tT-0.1]) cube([11,6,27.1]);
    translate([0,P0,zh]) aY() rotate(180) corteG(6); }
  for(x=[-Sl+Se-j-11,Se+j+8]) translate([x,P0+0.1,tT-0.1]) rotate([90,0,90])
    linear_extrude(3) polygon([[0,0],[-24,0],[-24,3],[0,27]]);
}
// Canal para 4 cables de servo: se meten de lado bajo los ganchos. El ojal deja pasar un conector.
module canal(x0,x1){ h=4.6;
  for(s=[-1,1]) translate([x0,s>0?5.2:-6.6,-0.1]) cube([x1-x0,1.4,h+0.1]);
  for(i=[0:2]) translate([x0+0.5+i*(x1-x0-7)/2,0,0]) mirror([0,i%2,0]) rotate([90,0,90]) linear_extrude(6) polygon([[5.9,h-3.9],[5.9,h-0.1],[2.1,h-0.1]]); }
module ojal(x,y){ hull() for(a=[-2.6,2.6]) translate([x,y+a,-20]) cylinder(d=5,h=40); }
module brazo(){ translate([0,U0,-2.5]) aYn() canal(21,55); difference(){
    translate([0,U0,0]) aY() linear_extrude(tU) hull(){ circle(r=15); translate([L1+4,0]) square([17,20],center=true); }
    translate([0,U0,0]) aY() hornG(tU);
    translate([L1,U1,0]) aYn() rotate(180) corteM(tU);
    translate([0,U0,-2.5]) aYn() ojal(61,0); } }
module antebrazo(){ translate([0,F1,-2.5]) aY() canal(28,55); difference(){
    translate([0,F1,0]) aYn() linear_extrude(tF) hull(){ circle(r=10); translate([L2+4,0]) square([17,20],center=true); }
    translate([0,F1,0]) aYn() hornM(tF,false);
    translate([L2,F1,0]) aYn() rotate(180) corteM(tF);
    translate([0,F1,-2.5]) aY() ojal(61,0); } }
// La pinza abre de lado (tangencial): así cabe junto a las paredes de la arena
module lado(){ rotate([-90,0,0]) children(); }
module pinza(){ zi=-cubo/2; g=15.5; tip=TCP+8;
  difference(){
    union(){
      translate([0,G0-1,0]) multmatrix([[1,0,0,0],[0,0,1,0],[0,1,0,0]]) linear_extrude(tG+1) union(){
        hull(){ translate([29,-16]) circle(r=10); translate([30,20]) circle(r=10); }
        translate([30,22]) circle(r=13.8);
        hull(){ translate([27,zi-g/2]) circle(r=g/2); translate([45,zi-g]) square([2,g]); } }
      translate([40,G0-1,zi-g]) cube([tip-40,anchoP+1,g]);
      translate([0,0,W1-tW]) linear_extrude(tW) intersection(){           // pared del horn
        hull(){ circle(r=9); translate([20,G0-1]) square([1,10-G0]); translate([37.3,G0-1]) square([1,tG+0.7]); }
        translate([-20,G0-1]) square([80,40]); }
    }
    translate([-50,G0-9,-60]) cube([200,9,120]);                  // cara de impresión
    translate([0,0,W1]) rotate([180,0,0]) hornM(tW,false);
    translate([29,0,-18.5]) rotate([90,0,0]) cylinder(d=8.6,h=60,center=true);   // los cables del dedo cruzan la placa
    translate([20.5,0,W1-tW/2]) for(n=[-1.5,4]) translate([0,n,0]) cube([4,2,10],center=true);   // cincho
    translate([pv[0],G0,pv[1]]) aY() rotate(90) corteM(tG);
    yk=G0+(anchoP-Kw)/2; xk=tip-3-Kl;
    translate([xk,yk,zi-g-1]) cube([Kl,Kw,g-2+1]);
    translate([xk,yk,zi-3]) cube([Kl,Kw,4]); hull(){ translate([xk,yk,zi-1.3]) cube([Kl,Kw,.01]); translate([xk-1.2,yk-1.2,zi-.01]) cube([Kl+2.4,Kw+2.4,1]); }   // bisel: las rondanas de la rueda se atoraban en el borde   // ventana de la palanca: pareja con el hueco (2026-12-06, pedido del usuario; el switch lo sujetan los tornillos)
    for(a=[-1,1]) translate([xk+Kl-10.2+a*Kag/2,0,zi-2-Kh+2.9-(is_undef($kdz)?3:$kdz)]){   // 2026-12-06: prueba 3 validada (3 mm más hondo); invertido para que la rueda apunte a la punta, encima del cubo
        // el tornillo NO rosca en el switch: entra por arriba, lo cruza y rosca en la pared de enfrente
      translate([0,yk+Kw-0.1,0]) aY() cylinder(d=p_G,h=1.4,$fn=20);          // paso por 1.2 mm de pared
      translate([0,yk+Kw+1.2,0]) aY() cylinder(d=5.2,h=9,$fn=24);           // cabeza escondida
      translate([0,yk-4,0]) aY() cylinder(d=d_SW,h=4.1,$fn=6); }   // 2026-12-06: d=2.2 quedó flojo; hexágono 2.0 (1.73 entre caras). Piloto de 4 mm (como en las orejas del MG996R): tornillo de 10 a 12 mm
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
    for(x=[x0+4:4:x1-2]) translate([x,G0-1,z1]) aY() cylinder(d=1,h=anchoP+2,$fn=12); // agarre (no-tornillo)
  }
  // la zona del horn queda fuera del corte plano
  difference(){
    translate([0,y0,0]) aY() linear_extrude(tD) hull(){ circle(r=8); translate([15,0]) circle(r=5.5); }
    translate([0,y0,0]) aY() hornM(tD,false);
  }
}
module sector(con_meta=false){ an=360/ns-0.1;
  difference(){
    union(){ rotate(-an/2) rotate_extrude(angle=an,$fn=240){
        translate([ri-1,0]) square([ro-ri+1,ps]); translate([ro-1.6,0]) square([1.6,hp+ps]);
        polygon([[ri-2,0],[ri+0.3,0],[ri-19.4,hp],[ri-21.6,hp]]); } }
    for(s=[-1,1],r=[ri+14,ro-12]) rotate(s*180/ns) translate([r,-s*9,-1]) cylinder(d=6.2,h=9);
    translate([rm,0,ps]) hueco_placa();               // marca del perímetro
    if(con_meta) translate([rmeta,0,0]){ translate([0,0,ps]) hueco_placa();
      difference(){ translate([0,0,ps]) cube([50,50,1],center=true); cube([46,46,20],center=true); } }
  } }
// Códigos: placas de 28 x 28 que se encajan en el piso y en el cubo. Se imprimen juntas, boca abajo y con la primera capa en dos colores: un solo cambio
include <marcas.scad>
ids=[for(i=[10:17]) i,20,for(i=[0:5]) i];
pt=1; tc=[[8,8],[-8,-8],[8,-8],[-8,8]];                                          // grosor de la placa y sus 4 pernitos
function nombre(i)=i==20?"META":i>=10?str("P",i-9):str("C",i+1);
module tinta(id){ c=21.6/6; m=marca_bits(id); mirror([1,0,0]) linear_extrude(0.2) for(f=[0:5],k=[0:5]) if(m[f][k]==0) translate([(k-3)*c-0.01,(2-f)*c-0.01]) square(c+0.02); }
module placa(id){ difference(){ union(){ translate([-14,-14,0]) cube([28,28,pt]); for(p=tc) translate([p[0],p[1],pt-0.1]) cylinder(d=3.95,h=0.95); } tinta(id);   // no-tornillo: pernos de la placa
    translate([0,0,pt-0.3]) linear_extrude(1) text(nombre(id),size=5,halign="center",valign="center"); } }
module placa_lisa(){ translate([-14,-14,0]) cube([28,28,pt]); for(p=tc) translate([p[0],p[1],pt-0.1]) cylinder(d=3.95,h=0.95); }   // sin código: tapa los huecos de la arena   // no-tornillo
module hueco_placa(){ translate([-14.2,-14.2,-pt]) cube([28.4,28.4,9]); for(p=tc) translate([p[0],p[1],-pt-1.1]) cylinder(d=4.1,h=2); }   // z=0: cara visible
module perno(){ translate([0,0,za-0.3]) cylinder(d=5.9,h=ps+0.1); for(a=[0:90:359]) rotate(a) translate([2.9,0,za-0.3]) cylinder(d=0.8,h=ps-0.3,$fn=12); }   // costillas: entra a presión   // no-tornillo: perno de la arena
module union_a(){ hull() for(s=[-1,1]) translate([0,s*9,0]) cylinder(d=14,h=za-0.2); for(s=[-1,1]) translate([0,s*9,0]) perno(); }
module hueco_llave(){ translate([0,0,-1]) linear_extrude(4.3){ offset(delta=0.25) llave2d(); translate([60,-4.25]) square([5,8.5]); } }
module union_base(){ difference(){ union(){ translate([ri+14,0,0]) union_a(); translate([66,-12,0]) cube([ri+14-66,24,za-0.2]); } hueco_llave(); } }
module lengua2d(){ translate([-4,-5]) square([11,10]); translate([6,-9]) square([6,18]); }   // x=0 en la cara de la caja
module union_caja(){ translate([ro-12,0,0]) union_a(); translate([ro-12,-10,0]) cube([203-ro+12,20,za-0.2]); translate([206,0,0]) linear_extrude(1.8) lengua2d(); }
module cubo_p(){ n=cubo-2*pt; difference(){ cube(n); translate([1,1,1]*n/2) for(a=[[0,0,0],[180,0,0],[90,0,0],[-90,0,0],[0,90,0],[0,-90,0]]) rotate(a) for(p=tc) translate([p[0],p[1],n/2-1.1]) cylinder(d=4.1,h=2); } }   // 5 % de relleno; con una placa en cada cara mide 30
module arena(){ uniones(); for(i=[0:ns-1]) rotate(i*360/ns) translate([0,0,za]) sector(i==ns-1); }
module uniones(){ for(i=[0:ns-1]) rotate(i*360/ns){ rotate(180/ns) if(i!=3){
  if(i==1||i==5||i==7) union_base(); else translate([ri+14,0,0]) union_a();
  if(i==4) union_caja(); else translate([ro-12,0,0]) union_a(); } } }
/* ---------- Soporte del celular (eje x hacia la columna; el lente queda en x=0, y=0) ---------- */
xc=228; ct=36; cp=2; ch=140; ce2=35; nt=4;      // columna: distancia, lado, pared, tramo, espiga, número de tramos
fa=84; lb=17; lt=37;                            // ancho máximo del celular con funda; lente al borde lateral y al superior
zm=za+nt*ch+ce2;                                // altura de la ménsula
module cu(l,h){ translate([-l/2,-l/2,0]) cube([l,l,h]); }
zt2=24.6;   // altura de los tornillos de la torre sobre la base de cada unión
module ventana(){ for(m=[0,1]) mirror([m,0,0]) translate([ct/2-cp-1,0,zt2]) rotate([0,90,0]) cylinder(d=p_G,h=cp+2,$fn=20); }   // paso del tornillo (2026-12-06: antes era un clic que se salía)
module espiga(){ w=(ct-2*cp-0.2)/2;   // más justa: holgura 0.1 por lado
  difference(){ cu(2*w,ce2-0.5); translate([0,0,-1]) cu(2*w-5.2,99);
    for(m=[0,1]) mirror([m,0,0]) translate([w-4,0,zt2]) rotate([0,90,0]) cylinder(d=d_Gh,h=5,$fn=6); } }   // autorroscante MG996R. Hexágono con punta arriba (2026-12-06): horizontal el círculo salía óvalo y no ajustaba; así no se cae el techo y el tornillo muerde en las caras planas (1.9). Sin soportes.
module tramo(){ difference(){ cu(ct,ch); translate([0,0,-1]) cu(ct-2*cp,ch-7);
      hull(){ translate([0,0,ch-8.01]) cu(ct-2*cp,0.01); translate([0,0,ch-4]) cu(ct-2*cp-5.6,9); } ventana(); }
  translate([0,0,ch]) espiga(); }
module pie(){ difference(){ union(){           // se imprime en diagonal; las arenas lo aprisionan y llega hasta la base del brazo
      hull(){ translate([66,-12,0]) cube([10,24,za-0.2]); for(y=[-38,38]) translate([125,y,0]) cylinder(r=6,h=za-0.2); for(y=[-40,40]) translate([245,y,0]) cylinder(r=6,h=za-0.2); }
      for(x=[ri+14,ro-12],y=[-9,9]) translate([x,y,0]) perno();
      for(y=[-26,20]) hull(){ translate([191,y,0]) cube([58,6,za]); translate([206,y,0]) cube([43,6,za+12]); }
      translate([xc,0,0]) cu(ct+8,za+12); }
    translate([xc,0,za]) cu(ct+0.5,99); hueco_llave(); }
  translate([xc,0,za-0.1]) espiga(); }
module hueco_broche(){ for(x=[99,113],y=[-15,15]) translate([x-2.65,y-2.2,-1]) cube([5.3,4.4,99]); }
module broche(){ linear_extrude(4) difference(){ union(){ translate([-4,-1.6]) square([8,1.6]); translate([-2.5,-0.1]) square([5,9.5]);
    for(m=[0,1]) mirror([m,0]) polygon([[2,7.4],[3,7.4],[3,7.9],[1.9,9.8],[1.5,9.8]]); } translate([-1.2,0.6]) square([2.4,20]); } }   // se imprime acostado
module pone_broches(){ for(x=[99,113],y=[-15,15]) translate([x,y+2,zm+5+2.2]) rotate([-90,0,0]) translate([0,0,-4]) broche(); }
module mensula(){ // z=0 cara inferior de la placa
  x0=92; difference(){ union(){ translate([x0,-25,0]) cube([xc+ct/2-x0,50,5]); translate([xc,0,-ce2]) cu(ct,ce2+1);
      for(y=[-18,15]) translate([0,y+3,0]) rotate([90,0,0]) linear_extrude(3) polygon([[x0+30,0.5],[x0+30,-6],[xc-ct/2+1,-ce2],[xc-ct/2+1,0.5]]); }
    translate([xc,0,-ce2-1]) cu(ct-2*cp,ce2+1); translate([xc,0,-ce2]) ventana();
    hueco_broche(); } }
module charola(){ p=4; difference(){ union(){
      translate([-lt-3,lb-fa-3,0]) cube([120+lt+3,fa+6,p]);
      translate([-lt-3,lb-fa-3,0]) cube([3,fa+6,p+9]);
      for(x=[[-lt-3,36],[75,45]]) translate([x[0],lb,0]) cube([x[1],3,p+9]);      // deja libres los botones
      for(x=[[-lt-3,36],[75,45]]) translate([x[0],lb-fa-3,0]) cube([x[1],3,p+9]); }
    translate([-lt+4,-32,-1]) cube([84,lb+27,9]);                                 // ventana de la cámara
    for(y=[lb-1,lb-fa-4]) translate([60,y,-1]) cube([9,5,9]);                     // muescas para la liga
    hueco_broche(); for(x=[99,113],y=[-15,15]) translate([x-4.3,y-2.4,2.2]) cube([8.6,4.8,9]); } }
module celular(){ translate([-lt,lb-78,0]) cube([163,78,9]); }
module soporte(con_cel=false,con_pie=true){ rotate(157.5){ if(con_pie) pie(); for(i=[0:nt-1]) translate([xc,0,za+i*ch]) tramo(); translate([0,0,zm]) mensula(); translate([0,0,zm+5]) charola(); pone_broches(); if(con_cel) translate([0,0,zm+9]) celular(); } }
// Caja: protoboard de 400 puntos (83 x 55) con la ESP32; regulador XL4016 con pantalla (64 x 47 x 26), adaptador de jack con tornillos (38 x 14), regleta, capacitor e interruptor
kx=92; ky=168; kz=46; rx=12.5; ry=95.5; ax=61.5;                                  // rx,ry: esquina del regulador; ax: lado del adaptador
module grapa(x,y){ translate([x,y,1.5]) difference(){ translate([-1.5,-4.5,0]) cube([3,9,4.5]); translate([-9,-2.7,1]) cube([18,5.4,2.2]); } }   // paso del cincho
module caja(){ difference(){ cube([kx,ky,kz]);
    translate([2,2,2]) cube([kx-4,ky-4,99]);
    translate([-1,20,2]) cube([4,96,9]);                                   // cables del brazo
    translate([ax+7.5,ky-3,8.5]) rotate([-90,0,0]) cylinder(d=13,h=9);     // jack de 12 V
    translate([ax+7.5-9.7,ky-3,20]) cube([19.4,4,13.2]);                   // interruptor KCD1 (a presión)
    translate([20,-1,14]) cube([26,4,18]);                                 // USB hacia la computadora
    translate([0,ky/2,-1]) linear_extrude(3.1) offset(delta=0.25) lengua2d();   // se baja sobre la lengua de union_caja
    for(x=[2,kx-2],y=[28,98]) translate([x,y,kz-2.4]) rotate([-90,0,0]) cylinder(d=1.6,h=31,$fn=20); }   // no-tornillo: clic de la tapa
  for(m=[0,1],k=[0,1]) translate([rx+23.5,ry+32,0]) mirror([m,0,0]) mirror([0,k,0]) difference(){      // esquinas del regulador
    translate([18,26.5,1.5]) cube([7,7,8.5]); translate([0,0,6]) cube([24,32.5,9]); }
  for(x=[rx+3,rx+44]) grapa(x,ry+32);
  for(p=[[ax-1.5,ky-41.5],[ax+15,ky-22]]) translate([p[0],p[1],1.5]) cube([1.5,ky-7.5-p[1],8]);         // cuna del adaptador
  translate([ax-1.5,ky-43,1.5]) cube([4,1.5,8]); translate([ax+12.5,ky-43,1.5]) cube([4,1.5,8]); }
module tapa(){ difference(){ union(){ cube([kx,ky,2]); translate([2.3,2.3,0]) cube([kx-4.6,ky-4.6,6]); for(x=[2.3,kx-2.3],y=[28.5,98.5]) translate([x,y,4.4]) rotate([-90,0,0]) cylinder(d=1.2,h=30,$fn=20); }   // no-tornillo: clic
    translate([4,4,2]) cube([kx-8,ky-8,9]); for(y=[14:9:ky-14]) translate([14,y,-1]) cube([kx-28,3.5,9]); } }
module pone_caja(){ rotate(202.5) translate([206,-ky/2,0]) children(); }
module esp(){ translate([5.5,6,2]){ cube([55,83,9]); translate([13.5,2,17]) cube([28,55,2]); translate([23,-1,19]) cube([9,7,3]); translate([18.5,35,19]) cube([18,20,3]);
    for(x=[14.5,38.5]) translate([x,5,9]) cube([2.5,48,8]); } }
module corriente(){ translate([rx,ry,6]){ cube([47,64,1.6]); translate([2,20,1.6]) cube([30,24,12]); translate([36,8,1.6]) cube([9,48,24]);
    for(y=[1,54]) translate([4,y,1.6]) cube([14,9,10]); translate([24,52,1.6]) cylinder(d=10,h=16); }
  translate([ax+0.5,ky-40.5,2]){ translate([0,0,0.2]) cube([14,30,12]); translate([7,30,6.3]) rotate([-90,0,0]) difference(){ cylinder(d=11,h=9); translate([0,0,1]) cylinder(d=6,h=19); } }
  translate([67,91,2]){ cube([18,33,12]); for(y=[4:8.2:30]) translate([4,y,12]) cylinder(d=5,h=2); }
  translate([83.2,138,2]) cylinder(d=12.5,h=24);
  translate([ax+7.5-9.4,ky-18,20.2]) cube([18.8,18,12.8]); translate([ax+7.5-10.5,ky,19]) cube([21,2,15]); }  // regulador, adaptador, regleta, capacitor, interruptor
module prueba(){ // engranes, eje, columna y unión: comprobar antes de imprimir lo grande
  difference(){ union(){ hull(){ cylinder(r=19,h=2.4); translate([ce,0,0]) cylinder(r=8,h=2.4); translate([ce+14,0,0]) cylinder(r=8,h=2.4); }
      cylinder(r=17,h=6); translate([ce,0,0]) cylinder(d=12,h=10); translate([ce,0,0]) cylinder(d=7.7,h=18.5); }
    translate([0,0,-1]) cylinder(r=13.25,h=99); translate([ce+14,0,-1]) cylinder(d=6.2,h=9); }
  translate([0,44,0]) difference(){ union(){ espina(zt,8,-1); translate([0,0,7.99]) cylinder(r1=9.3,r2=13,h=3.72); translate([0,0,11.7]) cylinder(r=13,h=6.3); } translate([0,0,-1]) cylinder(r=7,h=99); }  // eje corto, boca abajo
  translate([ce+9,48,8]) rotate([180,0,0]) engrane();
  translate([88,0,0]) difference(){ cu(ct,32); translate([0,0,-1]) cu(ct-2*cp,99); ventana(); }
  translate([96,48,0]) espiga();
  translate([ce+24,-27,0]){ cylinder(d=14,h=3); translate([0,0,3.3-za]) intersection(){ perno(); translate([0,0,za-0.3]) cylinder(d=9,h=9); } }
}
module probeta(){ // prueba de piezas antes de imprimir el brazo; hoy: hueco y agujeros del MG996R (lo demás ya está validado)
  difference(){ translate([-19,-14,0]) cube([58.5,28,4]);
    corteG(4); }
}

// 2026-12-07: prueba de los autorroscantes del MG90S antes de las piezas oficiales: 3 marcos con piloto 1.6 / 1.7 / 1.8 (número grabado)
module probetaM(dd,n){ difference(){ translate([-14,-11,0]) cube([39,22,6]); translate([0,0,6]) mirror([0,0,1]) corteM(6,dd);
  translate([-11,7,6-0.8]) linear_extrude(1) text(str(n),size=3.5,halign="center",valign="center"); } }   // no-tornillo
// 2026-12-07: prueba de los postes del MG996R tal como van en la base: 2 postes por oreja, separados, a la altura real (apoyo a 30 mm) y piso de 2 mm para apoyar el servo.
module prueba_postes(h=Ss-St,n=0){ difference(){ translate([-Se-j-Pw,-12,0]) cube([Sl+2*j+2*Pw,24,2]);
    if(n>0) translate([Sl/2-Se,0,1.2]) linear_extrude(1) text(str(h),size=6,halign="center",valign="center"); }   // no-tornillo: altura grabada en el piso
  for(a=[-1,1],b=[-1,1]) difference(){ translate([a<0?-Se-j-Pw:Sl-Se+j, b<0?-12:Pg, 1.9]) cube([Pw,12-Pg,h+0.1]);
    translate([Sl/2-Se+a*Sax/2,b*Saz/2,6]) cylinder(d=d_G,h=40); } }
/* ---------- Grupos móviles con sus servos ---------- */
module sv(i){
  if(i==0) translate([ce,0,piso]) rotate(-90) servoG();
  if(i==1) translate([0,P0-Ss,zh]) aY() rotate(180) servoG();
  if(i==2) translate([L1,U1+Ms,0]) aYn() rotate(180) servoM();
  if(i==3) translate([L2,F1+Ms,0]) aYn() rotate(180) servoM();
  if(i==4) lado() translate([pv[0],G0-Ms,pv[1]]) aY() rotate(90) servoM(); }
module pz(i){ if(i==0) base(); if(i==1) torreta(); if(i==2) brazo(); if(i==3) antebrazo(); if(i==4) lado() pinza(); if(i==5) lado() dedo();
  if(i==6) eje(); if(i==7) translate([ce,0,Ze]) engrane(); }
module g(i){ pz(i); sv(i); if(i==0) pz(7); if(i==1) pz(6); }
module ensamble(){
  color("#777") g(0); color("#ddd") arena();
  rotate(q[0]) translate([0,0,Zt]){ color("#bbb") g(1);
    translate([0,0,zh]) rotate([0,-q[1],0]){ color("#eee") g(2);
      translate([L1,0,0]) rotate([0,-q[2],0]){ color("#999") g(3);
        translate([L2,0,0]) rotate([0,-q[3],0]){ color("#ddd") g(4);
          translate([pv[0],pv[1],0]) rotate(q[4]) color("#555") g(5);
          color("#d33") translate([TCP,0,0]) cube(cubo,center=true); } } } }
}
n=ord(pieza[1])-48; k=pieza[0]; corta=len(pieza)==2;
if(corta&&k=="g"&&n==6) translate([TCP,0,0]) cube(cubo,center=true);
else if(corta&&k=="g"&&n==7) arena();
else if(corta&&k=="g"&&n==8) { soporte(true); pone_caja() cube([kx,ky,kz+2]); }
else if(pieza=="soporte") soporte();
else if(pieza=="soporte_visor") soporte(false,false);
else if(pieza=="uniones"){ uniones(); rotate(157.5) pie(); }
else if(pieza=="celular") rotate(157.5) translate([0,0,zm+9]) celular();
else if(pieza=="pie") rotate(45) translate([-158,0,0]) pie();
else if(pieza=="broche") broche();
else if(pieza=="union_base") translate([-90,0,0]) union_base();
else if(pieza=="union_caja") translate([-190,0,0]) union_caja();
else if(pieza=="i_union") intersection(){ base(); union(){ arena(); rotate(157.5) pie(); } }
else if(pieza=="tramo") tramo();
else if(pieza=="mensula") translate([-170,0,5]) rotate([180,0,0]) mensula();
else if(pieza=="charola") charola();
else if(pieza=="i_soporte") rotate(-157.5) intersection(){ rotate(157.5){ pie(); translate([xc,0,za+ch]) tramo(); translate([0,0,zm+5]) charola(); }
  union(){ arena(); rotate(157.5){ translate([xc,0,za]) tramo(); translate([0,0,zm]) mensula(); translate([0,0,zm+9]) celular(); } } }
else if(corta&&k=="g") g(n);
else if(corta&&k=="p") pz(n);
else if(corta&&k=="s") sv(n);
else if(corta&&k=="i") intersection(){ pz(n); translate([0,n==1?-.01:n==2||n==3?.01:0,n==0||n==4?.01:0]) sv(n); }  // debe salir vacío
else if(pieza=="i_engranes") intersection(){ translate([0,0,Zt]) rotate(fase) eje(); translate([ce,0,Ze]) rotate(-fase*zt/zs) engrane(); }
else if(pieza=="i_eje") intersection(){ translate([0,0,Zt]) eje(); base(); }
else if(pieza=="base") base();
else if(pieza=="eje") rotate([180,0,0]) eje();
else if(pieza=="engrane") translate([0,0,8]) rotate([180,0,0]) engrane();
else if(pieza=="torreta") torreta();
else if(pieza=="brazo") translate([0,0,U1]) rotate([-90,0,0]) brazo();
else if(pieza=="antebrazo") translate([0,0,-(F1-tF)]) rotate([90,0,0]) antebrazo();
else if(pieza=="pinza") translate([0,0,-G0]) rotate([90,0,0]) pinza();
else if(pieza=="dedo") translate([0,0,G0+anchoP]) rotate([-90,0,0]) dedo();
else if(pieza=="sector") sector();
else if(pieza=="placas") for(i=[0:14]) translate([(i%5-2)*31,(floor(i/5)-1)*31,0]) placa(ids[i]);
else if(pieza=="placas_negro") for(i=[0:14]) translate([(i%5-2)*31,(floor(i/5)-1)*31,0]) tinta(ids[i]);
else if(pieza=="prueba_torre"){ difference(){ cu(ct,32); translate([0,0,-1]) cu(ct-2*cp,99); ventana(); } translate([45,0,0]) espiga(); }   // tramo corto con ventana + espiga
else if(pieza=="prueba_sw1"||pieza=="prueba_sw2"||pieza=="prueba_sw3"){ n=ord(pieza[9])-48; $kdz=n;   // 2026-12-06: agujeros n mm más hundidos (la rueda sobresalía)
  difference(){ translate([0,0,-G0]) rotate([90,0,0]) intersection(){ pinza(); translate([44,G0-2,-cubo/2-17]) cube([35,30,19]); }
    translate([71.2,22.75,7.7]) rotate([90,0,90]) linear_extrude(2) text(str(n),size=7,halign="center",valign="center"); } }   // número grabado en la punta
else if(pieza=="prueba_switch") translate([0,0,-G0]) rotate([90,0,0]) intersection(){ pinza(); translate([44,G0-2,-cubo/2-17]) cube([35,30,19]); }   // la punta de la pinza con el hueco del microswitch
else if(pieza=="placas_lisas") for(i=[0:8]) translate([(i%3-1)*31,(floor(i/3)-1)*31,0]) placa_lisa();   // 8 del piso y 1 de la meta
else if(pieza=="cubo_liso") cube(cubo);
else if(pieza=="sector_meta") sector(true);
else if(pieza=="union") union_a();
else if(pieza=="cubo") cubo_p();
else if(pieza=="probeta") probeta();
else if(pieza=="prueba_postes") prueba_postes();
else if(pieza=="prueba_postes29") prueba_postes(29,1);
else if(pieza=="prueba_postes30") prueba_postes(30,1);
else if(pieza=="prueba_postes31") prueba_postes(31,1);
else if(pieza=="probeta_m") for(i=[0:2]) translate([0,i*25,0]) probetaM([1.6,1.7,1.8][i],i+1);   // no-tornillo: variantes de prueba
else if(pieza=="prueba") prueba();
else if(pieza=="caja") caja();
else if(pieza=="tapa") tapa();
else if(pieza=="esp") esp();
else if(pieza=="corriente") corriente();
else if(pieza=="i_corriente") intersection(){ union(){ caja(); esp(); translate([0,0,kz+2]) mirror([0,0,1]) tapa(); } corriente(); }
else if(pieza=="i_caja") intersection(){ union(){ soporte(); arena(); } pone_caja() caja(); }
else if(pieza=="nada"){}   // para incluir brazo.scad sin dibujar nada
else ensamble();
echo(medidas=[Zt,Hs,L1,L2,TCP,ce,U0,F1,G0,P0]);
