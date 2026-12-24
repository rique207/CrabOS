use std::io::{self,Write};
fn main(){
 let (w,h)=(2560,1600);let mut b=Vec::new();
 for j in 0..h {for i in 0..w {
 let x=i as f64/w as f64;let y=j as f64/h as f64;
 let d=((x-0.72).powi(2)+(y-0.46).powi(2)).sqrt();
 let mut c=[22.+33.*(-d*4.).exp(),21.+16.*(-d*4.).exp(),23.+7.*(-d*4.).exp()];
 for k in 0..14 {
 let f=k as f64/13.;let z=y-0.64-0.63*f+0.28*(x*4.8-2.65+f*1.5).sin()+0.68*(x-0.6);
 let hi=(-z.abs()*95.).exp();let v=(-z.abs()*6.).exp();
 if z>0. {
 let a=(x*2.7+0.4*f).sin().max(0.0);
 let ink=if k<4 {0.11+0.10*f} else if k<9 {1.0} else {0.065};
 let t=ink*a*(0.24+0.79*v);
 c=[21.+232.*t+hi*36.,19.+(40.+(k%5) as f64*21.)*t+hi*42.,19.+10.*t+hi*28.];
 }else{for a in &mut c{*a*=1.-0.29*(-z.abs()*33.).exp();}}
 }
 let noise=((((i*73+j*217)^((i+j*17)*53))%67) as f64/67.-0.5)*2.5;
 for a in c{b.push((a+noise).clamp(0.,255.)as u8)}
 }}print!("P6\n{w} {h}\n255\n");io::stdout().write_all(&b).unwrap();
}
