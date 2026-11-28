use macroquad::prelude::*;
use std::{fs, io::{ErrorKind,Read,Write}, net::{TcpListener,TcpStream,ToSocketAddrs}, sync::mpsc::{self,Receiver}, thread, time::Duration};

const WORLD:f32=840.; const BLOCK:f32=70.; const PORT:u16=47822; const SAVE:&str="veyra_rust_save.dat";
fn conf()->Conf{Conf{window_title:"Veyra Vice — Rust Edition".into(),window_width:1024,window_height:576,window_resizable:true,high_dpi:false,..Default::default()}}

#[derive(Clone,Copy,PartialEq)] enum Screen{Title,Play,Pause,Phone,Map,Multi}
#[derive(Clone,Copy,PartialEq)] enum CarKind{Sedan,Sports,Taxi,Police,Ambulance,Bus,Boat,Plane,Heli}
#[derive(Clone,Copy,PartialEq)] enum PedKind{Civilian,Gang,Police}
struct Building{x:f32,z:f32,w:f32,d:f32,h:f32,color:Color,label:String}
struct Tree{x:f32,z:f32,s:f32}
struct Car{p:Vec3,a:f32,v:f32,hp:f32,kind:CarKind,color:Color,ai:bool,axis:u8,dir:f32,turn:f32,siren:bool,wreck:bool}
struct Ped{p:Vec3,a:f32,hp:f32,kind:PedKind,alive:bool,t:f32,panic:f32,attack:f32}
struct Player{p:Vec3,a:f32,pitch:f32,hp:f32,armor:f32,stamina:f32,cash:i32,bank:i32,ammo:i32,reserve:i32,weapon:usize,car:Option<usize>,stars:u8,heat:f32,invuln:f32,mask:bool,crouch:bool,jump:f32}
struct Net{listener:Option<TcpListener>,stream:Option<TcpStream>,pending:Option<Receiver<Result<TcpStream,String>>>,buf:String,remote:Option<(Vec3,f32)>,status:String,t:f32}
impl Net{
 fn new()->Self{Self{listener:None,stream:None,pending:None,buf:String::new(),remote:None,status:"Offline — direct LAN".into(),t:0.}}
 fn host(&mut self){self.stream=None;self.pending=None;self.remote=None;match TcpListener::bind(("0.0.0.0",PORT)){Ok(l)=>{let _=l.set_nonblocking(true);self.listener=Some(l);self.status=format!("Hosting TCP {PORT}; share LAN IP.");},Err(e)=>self.status=format!("Host error: {e}")}}
 fn join(&mut self,ip:String){self.listener=None;self.stream=None;let(tx,rx)=mpsc::channel();self.pending=Some(rx);self.status=format!("Connecting to {ip}:{PORT}");thread::spawn(move||{let r=format!("{ip}:{PORT}").to_socket_addrs().map_err(|e|e.to_string()).and_then(|mut a|{let addr=a.next().ok_or_else(||"Invalid IP".to_owned())?;TcpStream::connect_timeout(&addr,Duration::from_secs(4)).map_err(|e|e.to_string())});let _=tx.send(r);});}
 fn poll(&mut self,p:Vec3,a:f32,dt:f32){if let Some(rx)=&self.pending{match rx.try_recv(){Ok(Ok(s))=>{let _=s.set_nonblocking(true);self.stream=Some(s);self.pending=None;self.status="LAN peer connected".into();},Ok(Err(e))=>{self.status=format!("Connect failed: {e}");self.pending=None;},Err(mpsc::TryRecvError::Disconnected)=>{self.pending=None;self.status="Connect thread stopped".into();},Err(mpsc::TryRecvError::Empty)=>{}}}
  if self.stream.is_none(){if let Some(l)=&self.listener{match l.accept(){Ok((s,a))=>{let _=s.set_nonblocking(true);self.stream=Some(s);self.status=format!("Player connected: {a}");},Err(e)if e.kind()==ErrorKind::WouldBlock=>{},Err(e)=>self.status=format!("Accept error: {e}")}}}
  self.t+=dt;if self.t>0.08{self.t=0.;if let Some(s)=&mut self.stream{let m=format!("{:0.2},{:0.2},{:0.2},{:0.3}\n",p.x,p.y,p.z,a);if let Err(e)=s.write_all(m.as_bytes()){if e.kind()!=ErrorKind::WouldBlock{self.stream=None;self.remote=None;self.status="Peer disconnected".into();}}}}
  if let Some(s)=&mut self.stream{let mut b=[0u8;512];match s.read(&mut b){Ok(0)=>{self.stream=None;self.remote=None;self.status="Peer disconnected".into();},Ok(n)=>{self.buf.push_str(&String::from_utf8_lossy(&b[..n]));while let Some(i)=self.buf.find('\n'){let line=self.buf[..i].to_owned();self.buf.drain(..=i);let v:Vec<&str>=line.split(',').collect();if v.len()==4{if let(Ok(x),Ok(y),Ok(z),Ok(a))=(v[0].parse::<f32>(),v[1].parse::<f32>(),v[2].parse::<f32>(),v[3].parse::<f32>()){self.remote=Some((vec3(x,y,z),a));}}}},Err(e)if e.kind()==ErrorKind::WouldBlock=>{},Err(e)=>{self.stream=None;self.remote=None;self.status=format!("Network error: {e}");}}}
 }
}

struct Game{
 screen:Screen,p:Player,buildings:Vec<Building>,trees:Vec<Tree>,cars:Vec<Car>,peds:Vec<Ped>,
 seed:u32,hour:f32,weather:u8,weather_t:f32,t:f32,fire:f32,reload:f32,mission:bool,stage:u8,notice:String,notice_t:f32,
 phone:i32,news:usize,radio:bool,net:Net,ip:String,edit_ip:bool,draw_dist:f32,invert:bool,fps:bool,minimap:bool,grab:bool,save_t:f32
}
impl Game{
 fn new()->Self{let mut g=Self{screen:Screen::Title,p:Player{p:vec3(420.,0.,420.),a:0.,pitch:0.,hp:100.,armor:35.,stamina:100.,cash:2500,bank:5000,ammo:12,reserve:96,weapon:1,car:None,stars:0,heat:0.,invuln:0.,mask:false,crouch:false,jump:0.},buildings:vec![],trees:vec![],cars:vec![],peds:vec![],seed:0xA17E2026,hour:16.5,weather:0,weather_t:160.,t:0.,fire:0.,reload:0.,mission:false,stage:0,notice:"Welcome to Veyra. The city is yours.".into(),notice_t:5.,phone:0,news:0,radio:false,net:Net::new(),ip:"192.168.1.2".into(),edit_ip:false,draw_dist:165.,invert:false,fps:false,minimap:true,grab:false,save_t:0.};g.make_world();g.load();g}
 fn rand(&mut self)->f32{self.seed=self.seed.wrapping_mul(1664525).wrapping_add(1013904223);self.seed as f64 as f32/u32::MAX as f32}
 fn r(&mut self,a:f32,b:f32)->f32{a+(b-a)*self.rand()}
 fn say(&mut self,s:impl Into<String>){self.notice=s.into();self.notice_t=3.4;}
 fn cursor(&mut self,v:bool){self.grab=v;set_cursor_grab(v);show_mouse(!v);}
 fn make_world(&mut self){
  let pal=[Color::from_rgba(209,184,151,255),Color::from_rgba(176,195,204,255),Color::from_rgba(225,205,174,255),Color::from_rgba(157,178,178,255),Color::from_rgba(192,162,148,255),Color::from_rgba(126,153,168,255)];
  for x in 0..12{for z in 0..12{let h=if(4..=7).contains(&x)&&(4..=7).contains(&z){self.r(25.,68.)}else{self.r(7.,30.)};let c=pal[(self.rand()*pal.len()as f32)as usize];let bx=x as f32*BLOCK+35.+self.r(-7.,7.);let bz=z as f32*BLOCK+35.+self.r(-7.,7.);let bw=self.r(22.,35.);let bd=self.r(22.,35.);self.buildings.push(Building{x:bx,z:bz,w:bw,d:bd,h,color:c,label:String::new()});}}
  for(x,z,w,d,h,n)in[(150.,225.,36.,34.,15.,"VEYRA BANK"),(330.,525.,42.,38.,20.,"CENTRAL HOSPITAL"),(270.,285.,28.,28.,12.,"AMMUNATION"),(450.,285.,36.,30.,16.,"VEYRA MOTORS"),(210.,465.,30.,26.,9.,"24/7 MART"),(510.,348.,34.,30.,16.,"VICE NIGHTCLUB"),(390.,348.,30.,26.,10.,"VEYRA ROAST"),(120.,600.,40.,42.,12.,"PORT WAREHOUSE")]{let color=pal[(self.rand()*pal.len()as f32)as usize];self.buildings.push(Building{x,z,w,d,h,color,label:n.into()});}
  for _ in 0..60{let x=self.r(14.,WORLD-14.);let z=self.r(14.,WORLD-14.);let s=self.r(0.7,1.5);self.trees.push(Tree{x,z,s});}
  for i in 0..18{let axis=(self.rand()*2.)as u8;let lane=(self.rand()*11.).floor()*BLOCK+30.;let p=if axis==0{vec3(self.r(0.,WORLD),0.,lane)}else{vec3(lane,0.,self.r(0.,WORLD))};let v=self.r(5.,12.);let color=pal[(self.rand()*pal.len()as f32)as usize];let dir=if self.rand()>0.5{1.}else{-1.};let turn=self.r(4.,12.);self.cars.push(Car{p,a:if axis==0{1.57}else{0.},v,hp:100.,kind:match i%9{0=>CarKind::Taxi,1=>CarKind::Sports,2=>CarKind::Bus,_=>CarKind::Sedan},color,ai:true,axis,dir,turn,siren:false,wreck:false});}
  self.cars.push(Car{p:vec3(710.,0.,160.),a:1.57,v:0.,hp:100.,kind:CarKind::Plane,color:WHITE,ai:false,axis:0,dir:1.,turn:0.,siren:false,wreck:false});
  self.cars.push(Car{p:vec3(740.,0.,590.),a:0.2,v:0.,hp:100.,kind:CarKind::Heli,color:Color::from_rgba(56,67,77,255),ai:false,axis:0,dir:1.,turn:0.,siren:false,wreck:false});
  self.cars.push(Car{p:vec3(795.,0.,330.),a:-1.3,v:0.,hp:100.,kind:CarKind::Boat,color:Color::from_rgba(230,86,94,255),ai:false,axis:0,dir:1.,turn:0.,siren:false,wreck:false});
  for i in 0..45{let k=if i%13==0{PedKind::Gang}else if i%19==0{PedKind::Police}else{PedKind::Civilian};let p=vec3(self.r(18.,WORLD-18.),0.,self.r(18.,WORLD-18.));let a=self.r(0.,6.28);let t=self.r(0.,20.);let attack=self.r(0.3,2.);self.peds.push(Ped{p,a,hp:100.,kind:k,alive:true,t,panic:0.,attack});}
 }
 fn save(&self){let p=&self.p;let s=format!("{:0.2}|{:0.2}|{:0.3}|{:0.1}|{:0.1}|{}|{}|{:0.2}|{}|{}\n",p.p.x,p.p.z,p.a,p.hp,p.armor,p.cash,p.bank,self.hour,p.stars,p.ammo);let _=fs::write(SAVE,s);}
 fn load(&mut self){if let Ok(s)=fs::read_to_string(SAVE){let v:Vec<&str>=s.trim().split('|').collect();if v.len()>=10{if let(Ok(x),Ok(z),Ok(a),Ok(h),Ok(ar),Ok(c),Ok(b),Ok(hour),Ok(stars),Ok(ammo))=(v[0].parse::<f32>(),v[1].parse::<f32>(),v[2].parse::<f32>(),v[3].parse::<f32>(),v[4].parse::<f32>(),v[5].parse::<i32>(),v[6].parse::<i32>(),v[7].parse::<f32>(),v[8].parse::<u8>(),v[9].parse::<i32>()){self.p.p=vec3(x.clamp(0.,WORLD),0.,z.clamp(0.,WORLD));self.p.a=a;self.p.hp=h.clamp(1.,100.);self.p.armor=ar.clamp(0.,100.);self.p.cash=c.max(0);self.p.bank=b.max(0);self.hour=hour.rem_euclid(24.);self.p.stars=stars.min(5);self.p.ammo=ammo.max(0);}}}}
 fn start(&mut self,fresh:bool){if fresh{self.p.p=vec3(420.,0.,420.);self.p.hp=100.;self.p.armor=35.;self.p.cash=2500;self.p.bank=5000;self.p.stars=0;self.p.car=None;self.mission=false;self.stage=0;}self.screen=Screen::Play;self.cursor(true);self.say("Welcome to Veyra. Yellow marker = story work.");}
 fn forward(&self)->Vec3{vec3(self.p.a.sin(),0.,self.p.a.cos()).normalize()}
 fn crime(&mut self,n:u8){self.p.stars=self.p.stars.saturating_add(n).min(5);self.p.heat=0.;self.say(format!("WANTED LEVEL: {} STAR{}",self.p.stars,if self.p.stars==1{""}else{"S"}));}
 fn hurt(&mut self,d:f32){if self.p.invuln>0.{return;}let a=d.min(self.p.armor);self.p.armor-=a;self.p.hp=(self.p.hp-(d-a)).max(0.);self.p.invuln=0.22;if self.p.hp<=0.{self.p.p=vec3(420.,0.,420.);self.p.car=None;self.p.hp=70.;self.p.armor=15.;self.p.stars=0;self.p.cash=(self.p.cash-250).max(0);self.say("Hospital fee $250. You have respawned.");}}
 fn collide(&self,p:Vec3,r:f32)->bool{self.buildings.iter().any(|b|p.x>b.x-b.w*0.5-r&&p.x<b.x+b.w*0.5+r&&p.z>b.z-b.d*0.5-r&&p.z<b.z+b.d*0.5+r)}
 fn update(&mut self,dt:f32){
  self.t+=dt;self.notice_t=(self.notice_t-dt).max(0.);self.fire=(self.fire-dt).max(0.);self.reload=(self.reload-dt).max(0.);self.p.invuln=(self.p.invuln-dt).max(0.);self.hour=(self.hour+dt*0.035).rem_euclid(24.);self.weather_t-=dt;
  if self.weather_t<=0.{self.weather=(self.rand()*4.)as u8;self.weather=self.weather.min(3);self.weather_t=self.r(140.,240.);self.say(format!("Weather: {}",["Clear","Rain","Storm","Overcast"][self.weather as usize]));}
  self.traffic(dt);self.npcs(dt);self.police(dt);
  if self.screen!=Screen::Play{return;}
  if is_key_pressed(KeyCode::Escape){self.screen=Screen::Pause;self.cursor(false);self.save();return;}if is_key_pressed(KeyCode::P){self.screen=Screen::Phone;self.phone=0;self.cursor(false);return;}if is_key_pressed(KeyCode::M){self.screen=Screen::Map;self.cursor(false);return;}if is_key_pressed(KeyCode::F5){self.screen=Screen::Multi;self.cursor(false);return;}
  if is_key_pressed(KeyCode::Tab){self.cursor(!self.grab);}if is_key_pressed(KeyCode::V){self.p.mask=!self.p.mask;self.say(if self.p.mask{"Mask on."}else{"Mask off."});}if is_key_pressed(KeyCode::C){self.p.crouch=!self.p.crouch;}
  for(i,key)in[(0,KeyCode::Key1),(1,KeyCode::Key2),(2,KeyCode::Key3),(3,KeyCode::Key4),(4,KeyCode::Key5),(5,KeyCode::Key6)]{if is_key_pressed(key){self.p.weapon=i;}}
  if is_key_pressed(KeyCode::R)&&self.p.ammo<30&&self.p.reserve>0&&self.reload<=0.{self.reload=1.;self.say("Reloading...");}if self.reload>0.&&self.reload<=dt+0.01{let n=(30-self.p.ammo).min(self.p.reserve);self.p.ammo+=n;self.p.reserve-=n;self.say("Reloaded.");}
  if is_key_pressed(KeyCode::E)||is_key_pressed(KeyCode::F){self.interact();}if is_mouse_button_down(MouseButton::Left)&&self.p.car.is_none(){self.shoot();}
  let md=mouse_delta_position();if self.grab{self.p.a-=md.x*3.4;let inv=if self.invert{1.}else{-1.};self.p.pitch=(self.p.pitch+md.y*inv*3.).clamp(-1.15,1.15);}
  let turn=1.8*dt;if is_key_down(KeyCode::Left){self.p.a-=turn;}if is_key_down(KeyCode::Right){self.p.a+=turn;}if is_key_down(KeyCode::Up){self.p.pitch=(self.p.pitch+turn*0.7).clamp(-1.15,1.15);}if is_key_down(KeyCode::Down){self.p.pitch=(self.p.pitch-turn*0.7).clamp(-1.15,1.15);}
  self.move_player(dt);self.mission_update();self.save_t+=dt;if self.save_t>90.{self.save_t=0.;self.save();}
 }
 fn move_player(&mut self,dt:f32){
  if let Some(i)=self.p.car{if let Some(c)=self.cars.get_mut(i){let throttle=if is_key_down(KeyCode::W){1.}else if is_key_down(KeyCode::S){-1.}else{0.};let steer=(if is_key_down(KeyCode::D)||is_key_down(KeyCode::Right){1.}else{0.})-(if is_key_down(KeyCode::A)||is_key_down(KeyCode::Left){1.}else{0.});let max=match c.kind{CarKind::Sports=>46.,CarKind::Plane=>75.,CarKind::Boat=>30.,CarKind::Heli=>35.,CarKind::Bus=>24.,_=>34.};c.v=(c.v+throttle*20.*dt).clamp(-max*0.45,max);c.v*=1.-dt*if is_key_down(KeyCode::Space){2.8}else{0.55};c.a+=steer*dt*(1.2+c.v.abs()*0.035)*if c.v<0.{-1.}else{1.};let f=vec3(c.a.sin(),0.,c.a.cos());if c.kind==CarKind::Plane||c.kind==CarKind::Heli{let lift=(if is_key_down(KeyCode::Space){1.}else{0.})-(if is_key_down(KeyCode::LeftShift){1.}else{0.});c.p.y=(c.p.y+lift*15.*dt).clamp(0.,120.);}c.p+=f*c.v*dt;if c.p.x<5.||c.p.x>WORLD-5.||c.p.z<5.||c.p.z>WORLD-5.{c.v*=-0.45;c.p.x=c.p.x.clamp(5.,WORLD-5.);c.p.z=c.p.z.clamp(5.,WORLD-5.);}self.p.p=c.p;self.p.a=c.a;}return;}
  let f=self.forward();let r=vec3(f.z,0.,-f.x);let mut m=Vec3::ZERO;if is_key_down(KeyCode::W){m+=f;}if is_key_down(KeyCode::S){m-=f;}if is_key_down(KeyCode::D){m+=r;}if is_key_down(KeyCode::A){m-=r;}if m.length_squared()>0.{m=m.normalize();let sprint=is_key_down(KeyCode::LeftShift)&&self.p.stamina>1.;let speed=if sprint{10.}else if self.p.crouch{2.}else{5.2};let q=self.p.p+m*speed*dt;if !self.collide(q,0.7){self.p.p=q;}if sprint{self.p.stamina=(self.p.stamina-15.*dt).max(0.);}}else{self.p.stamina=(self.p.stamina+10.*dt).min(100.);}
  if is_key_pressed(KeyCode::Space)&&self.p.jump<=0.{self.p.jump=0.65;}if self.p.jump>0.{self.p.jump=(self.p.jump-dt).max(0.);}self.p.p.x=self.p.p.x.clamp(3.,WORLD-3.);self.p.p.z=self.p.p.z.clamp(3.,WORLD-3.);
  let crash=self.cars.iter().any(|c|!c.wreck&&c.p.y<2.&&c.v.abs()>5.&&c.p.distance(self.p.p)<2.);if crash{self.hurt(8.);}
 }
 fn traffic(&mut self,dt:f32){let p=self.p.p;for i in 0..self.cars.len(){if self.cars[i].ai&&!self.cars[i].wreck{let c=&mut self.cars[i];c.turn-=dt;if c.turn<=0.{c.turn=5.+(i%11)as f32;if c.axis==0{c.axis=1;c.p.z=(c.p.z/BLOCK).round()*BLOCK+30.;}else{c.axis=0;c.p.x=(c.p.x/BLOCK).round()*BLOCK+30.;}if(i+self.t as usize)%3==0{c.dir*=-1.;}}if c.axis==0{c.p.x+=c.v*c.dir*dt;c.a=if c.dir>0.{1.57}else{-1.57};}else{c.p.z+=c.v*c.dir*dt;c.a=if c.dir>0.{0.}else{3.14};}if c.p.x<0.{c.p.x=WORLD;}if c.p.x>WORLD{c.p.x=0.;}if c.p.z<0.{c.p.z=WORLD;}if c.p.z>WORLD{c.p.z=0.;}}if self.p.stars>0&&self.cars[i].kind==CarKind::Police&&!self.cars[i].wreck&&self.cars[i].p.distance(p)<150.{let c=&mut self.cars[i];let d=p-c.p;c.a=d.x.atan2(d.z);c.p+=vec3(c.a.sin(),0.,c.a.cos())*(14.+self.p.stars as f32*2.)*dt;c.siren=true;}}}
 fn npcs(&mut self,dt:f32){for p in &mut self.peds{if !p.alive{continue;}p.t+=dt;p.attack=(p.attack-dt).max(0.);if p.panic>0.{p.panic=(p.panic-dt).max(0.);let d=p.p-self.p.p;p.a=d.x.atan2(d.z);p.p+=vec3(p.a.sin(),0.,p.a.cos())*5.*dt;}else if p.kind==PedKind::Gang&&p.p.distance(self.p.p)<26.{let d=self.p.p-p.p;p.a=d.x.atan2(d.z);}else{p.a+=(p.t*0.28).sin()*0.35*dt;p.p+=vec3(p.a.sin(),0.,p.a.cos())*(0.7+(p.t*0.7).sin().abs())*dt;if p.p.x<8.||p.p.x>WORLD-8.||p.p.z<8.||p.p.z>WORLD-8.{p.a+=3.14;}}}let d=self.peds.iter().filter(|p|p.alive&&p.kind==PedKind::Gang&&p.p.distance(self.p.p)<18.&&p.attack<0.05).count()as f32*3.5*dt;if d>0.{self.hurt(d);}}
 fn police(&mut self,dt:f32){if self.p.stars==0{self.p.heat=0.;return;}let mut near=9999f32;for p in &self.peds{if p.alive&&p.kind==PedKind::Police{near=near.min(p.p.distance(self.p.p));}}for c in &self.cars{if c.kind==CarKind::Police&&!c.wreck{near=near.min(c.p.distance(self.p.p));}}let count=self.cars.iter().filter(|c|c.kind==CarKind::Police&&!c.wreck).count();if near>160.&&count<self.p.stars as usize+1{let x=self.r(-50.,50.);let z=self.r(-50.,50.);self.cars.push(Car{p:self.p.p+vec3(x,0.,z),a:0.,v:0.,hp:100.,kind:CarKind::Police,color:Color::from_rgba(31,61,107,255),ai:false,axis:0,dir:1.,turn:0.,siren:true,wreck:false});}if near>85.{self.p.heat+=dt;}else{self.p.heat=0.;}if self.p.heat>24.{self.p.stars=self.p.stars.saturating_sub(1);self.p.heat=0.;self.say("Police lost your trail.");}}
 fn shoot(&mut self){if self.fire>0.||self.reload>0.{return;}if self.p.weapon>0{if self.p.ammo<=0{self.say("Empty magazine — press R.");self.fire=0.2;return;}self.p.ammo-=1;}self.fire=[0.45,0.22,0.10,0.75,0.12,0.85][self.p.weapon.min(5)];let o=self.p.p+vec3(0.,1.45,0.);let d=vec3(self.p.a.sin()*self.p.pitch.cos(),self.p.pitch.sin(),self.p.a.cos()*self.p.pitch.cos()).normalize();let mut found=None;let mut best=80.;for(i,p)in self.peds.iter().enumerate(){if !p.alive{continue;}let v=p.p+vec3(0.,1.1,0.)-o;let dist=v.dot(d);if dist>0.&&dist<best&&(v-d*dist).length()<1.7{best=dist;found=Some(i);}}if let Some(i)=found{let dmg=[16.,34.,18.,65.,24.,110.][self.p.weapon.min(5)];let kind;let dead;{let p=&mut self.peds[i];p.hp-=dmg;p.panic=6.;kind=p.kind;dead=p.hp<=0.;if dead{p.alive=false;}}if kind==PedKind::Civilian{self.crime(1);}else if kind==PedKind::Police{self.crime(2);}if dead&&kind==PedKind::Gang{self.p.cash+=45;self.say("Gang member down. +$45.");}}else{self.say("Shot fired.");}}
 fn interact(&mut self){if let Some(i)=self.p.car{let c=&self.cars[i];self.p.p=c.p+vec3(c.a.cos(),0.,-c.a.sin())*3.;self.p.car=None;self.say("Exited vehicle.");return;}let mut index=None;let mut best=7.;for(i,c)in self.cars.iter().enumerate(){if c.wreck&&c.ai{continue;}let d=c.p.distance(self.p.p);if d<best{best=d;index=Some(i);}}if let Some(i)=index{self.p.car=Some(i);self.p.p=self.cars[i].p;self.p.a=self.cars[i].a;self.say("Vehicle entered. WASD drive; Space handbrake; F exit.");return;}if self.mission{let t=if self.stage==0{vec3(600.,0.,660.)}else{vec3(420.,0.,420.)};if self.p.p.distance(t)<22.{self.stage+=1;if self.stage>=2{self.mission=false;self.stage=0;self.p.cash+=800;self.say("First Job complete. +$800.");}else{self.say("Package secured. Deliver it to Plaza.");}return;}}if self.p.p.distance(vec3(420.,0.,420.))<22.{self.mission=true;self.stage=0;self.say("FIRST JOB: collect the package at the Port.");return;}if self.p.p.distance(vec3(210.,0.,465.))<20.&&self.p.cash>=35{self.p.cash-=35;self.p.hp=(self.p.hp+20.).min(100.);self.say("Snack purchased. Health restored.");return;}if self.p.p.distance(vec3(150.,0.,225.))<22.{self.screen=Screen::Phone;self.phone=5;self.cursor(false);return;}if self.p.p.distance(vec3(270.,0.,285.))<22.{self.screen=Screen::Phone;self.phone=6;self.cursor(false);return;}if self.p.p.distance(vec3(450.,0.,285.))<22.{self.screen=Screen::Phone;self.phone=7;self.cursor(false);return;}self.say("Nothing to interact with here.");}
 fn mission_update(&mut self){if self.mission{let t=if self.stage==0{vec3(600.,0.,660.)}else{vec3(420.,0.,420.)};if self.p.p.distance(t)<8.{self.stage+=1;if self.stage>=2{self.mission=false;self.stage=0;self.p.cash+=800;self.say("Job complete. Earned $800.");}else{self.say("Package secured — deliver it to Plaza.");}}}}
 fn service(&mut self,medic:bool){if medic{self.p.hp=(self.p.hp+45.).min(100.);self.p.armor=(self.p.armor+10.).min(100.);}let kind=if medic{CarKind::Ambulance}else{CarKind::Police};self.cars.push(Car{p:self.p.p+vec3(28.,0.,-35.),a:self.p.a,v:0.,hp:100.,kind,color:if medic{WHITE}else{Color::from_rgba(31,65,130,255)},ai:false,axis:0,dir:1.,turn:0.,siren:true,wreck:false});self.say(if medic{"Medic dispatched. Health restored."}else{"Police dispatch called."});}
 fn phone_click(&mut self,mx:f32,my:f32,x:f32,y:f32){if self.phone==0{let c=((mx-x-18.)/108.).floor()as i32;let r=((my-y-120.)/103.).floor()as i32;let i=r*3+c;if c<0||c>2||r<0||r>3{return;}match i{0=>self.service(false),1=>self.service(true),2|3|5|6|7|9=>self.phone=i,4=>self.screen=Screen::Map,8=>{self.radio=!self.radio;self.say(if self.radio{"Radio ON."}else{"Radio OFF."});},10=>self.screen=Screen::Multi,_=>{}}}else{match self.phone{2=>self.news+=1,5=>{if my<y+290.&&mx<x+178.&&self.p.cash>=100{self.p.cash-=100;self.p.bank+=100;}else if my<y+290.&&self.p.bank>=100{self.p.bank-=100;self.p.cash+=100;}},6=>{if my<y+290.&&self.p.cash>=180{self.p.cash-=180;self.p.ammo+=30;self.p.reserve+=60;}else if self.p.cash>=250{self.p.cash-=250;self.p.hp=100.;}},7=>{let k=if mx<x+178.{CarKind::Sports}else{CarKind::Sedan};self.cars.push(Car{p:self.p.p+vec3(5.,0.,6.),a:self.p.a,v:0.,hp:100.,kind:k,color:MAGENTA,ai:false,axis:0,dir:1.,turn:0.,siren:false,wreck:false});},9=>{if my<y+235.{self.draw_dist=if self.draw_dist>450.{180.}else{self.draw_dist+80.};}else if my<y+290.{self.invert=!self.invert;}else{self.fps=!self.fps;}},_=>{}}}}

 fn button(&self,x:f32,y:f32,w:f32,h:f32,label:&str){draw_rectangle(x,y,w,h,Color::from_rgba(40,67,94,245));draw_rectangle_lines(x,y,w,h,1.3,Color::from_rgba(111,192,220,255));let tw=measure_text(label,None,18,1.0).width;draw_text(label,x+(w-tw)*0.5,y+h*0.64,18.0,WHITE);}
 fn sprite_draw(&self,x:f32,y:f32,w:f32,h:f32,sx:f32,sy:f32,sw:f32,sh:f32){
  let shade=((sx as i32/40+sy as i32/40).rem_euclid(4)) as usize;
  let colors=[Color::from_rgba(71,132,174,255),Color::from_rgba(86,155,126,255),Color::from_rgba(174,112,103,255),Color::from_rgba(128,111,176,255)];
  draw_rectangle(x,y,w,h,Color::from_rgba(19,31,48,255));
  draw_rectangle(x+2.0,y+2.0,w-4.0,h-4.0,colors[shade]);
  draw_circle(x+w*0.5,y+h*0.5,(w.min(h)*0.22).max(2.0),Color::from_rgba(235,242,246,220));
  let _=(sw,sh);
 }
 fn world_draw(&self,night:f32){
  draw_cube(vec3(WORLD*0.5,-0.45,WORLD*0.5),vec3(WORLD+80.0,0.8,WORLD+80.0),None,if night>0.5{Color::from_rgba(24,33,43,255)}else{Color::from_rgba(87,114,85,255)});
  let road=Color::from_rgba(49,55,60,255);
  for i in 0..13{let c=i as f32*BLOCK+30.0;draw_cube(vec3(c,0.015,WORLD*0.5),vec3(11.0,0.06,WORLD),None,road);draw_cube(vec3(WORLD*0.5,0.016,c),vec3(WORLD,0.06,11.0),None,road);}
  let water=if night>0.5{Color::from_rgba(13,54,82,255)}else{Color::from_rgba(35,135,166,255)};
  draw_cube(vec3(805.0,-0.01,430.0),vec3(75.0,0.12,780.0),None,water);
  draw_cube(vec3(710.0,0.05,160.0),vec3(92.0,0.08,320.0),None,Color::from_rgba(49,53,58,255));
  // One building body and one simple facade strip each; avoid thousands of tiny window draw calls.
  for b in &self.buildings{
   if vec2(b.x-self.p.p.x,b.z-self.p.p.z).length()>self.draw_dist+65.0{continue;}
   draw_cube(vec3(b.x,b.h*0.5,b.z),vec3(b.w,b.h,b.d),None,b.color);
   draw_cube(vec3(b.x,b.h+0.10,b.z),vec3(b.w+0.4,0.20,b.d+0.4),None,Color::from_rgba(70,79,88,255));
   draw_cube(vec3(b.x,b.h*0.48,b.z-b.d*0.5-0.06),vec3(b.w*0.72,(b.h*0.42).min(5.0),0.10),None,if night>0.3{Color::from_rgba(208,172,105,255)}else{Color::from_rgba(66,117,143,255)});
  }
  for t in &self.trees{
   if vec2(t.x-self.p.p.x,t.z-self.p.p.z).length()>self.draw_dist{continue;}
   draw_cube(vec3(t.x,t.s,t.z),vec3(0.65*t.s,2.0*t.s,0.65*t.s),None,Color::from_rgba(101,74,48,255));
   draw_sphere(vec3(t.x,2.8*t.s,t.z),1.55*t.s,None,Color::from_rgba(35,112,72,255));
  }
  if night<0.75{draw_sphere(vec3(250.0+self.hour.sin()*420.0,120.0+self.hour.cos()*55.0,120.0),13.0,None,Color::from_rgba(255,221,150,255));}
 }
 fn entities(&self,night:f32){
  for(i,c)in self.cars.iter().enumerate(){
   if c.p.distance(self.p.p)<self.draw_dist+35.0{draw_car(c,self.p.car==Some(i),night);}
  }
  let mut shown=0;
  for p in &self.peds{
   if p.alive&&p.p.distance(self.p.p)<105.0&&shown<24{draw_person(p.p,p.a,p.kind,p.panic>0.0);shown+=1;}
  }
  if let Some((p,a))=self.net.remote{draw_person(p,a,PedKind::Civilian,false);}
  if self.weather==1||self.weather==2{
   for i in 0..18{let x=self.p.p.x+(self.t*28.0+i as f32*19.0).sin()*28.0;let z=self.p.p.z+(i as f32*11.0).sin()*25.0;draw_line_3d(vec3(x,18.0,z),vec3(x-1.0,14.0,z+1.0),Color::new(0.7,0.83,0.95,0.45));}
  }
 }
 fn marker(&self){
  if self.mission{
   let p=if self.stage==0{vec3(600.0,0.0,660.0)}else{vec3(420.0,0.0,420.0)};
   let pulse=0.8+(self.t*3.0).sin().abs()*0.2;
   draw_cube(vec3(p.x,0.18,p.z),vec3(2.4*pulse,0.18,2.4*pulse),None,YELLOW);
   draw_line_3d(vec3(p.x,0.2,p.z),vec3(p.x,10.0,p.z),YELLOW);
   draw_sphere(vec3(p.x,11.0,p.z),1.2,None,YELLOW);
  }
 }
 fn hud(&self){
  let w=screen_width();let h=screen_height();
  draw_rectangle(12.0,h-104.0,220.0,88.0,Color::new(0.02,0.04,0.08,0.78));
  draw_text(&format!("HEALTH {:03.0}",self.p.hp),24.0,h-80.0,18.0,WHITE);
  draw_rectangle(24.0,h-72.0,190.0,8.0,Color::from_rgba(55,59,65,255));
  draw_rectangle(24.0,h-72.0,190.0*self.p.hp/100.0,8.0,RED);
  draw_text(&format!("ARMOR {:03.0}",self.p.armor),24.0,h-46.0,16.0,WHITE);
  draw_rectangle(24.0,h-38.0,190.0,7.0,Color::from_rgba(55,59,65,255));
  draw_rectangle(24.0,h-38.0,190.0*self.p.armor/100.0,7.0,SKYBLUE);
  draw_rectangle(w-190.0,14.0,176.0,94.0,Color::new(0.02,0.04,0.08,0.78));
  draw_text(&format!("CASH {}",self.p.cash),w-174.0,42.0,24.0,GREEN);
  let stars="★".repeat(self.p.stars as usize);
  draw_text(&stars,w-174.0,65.0,18.0,GOLD);
  draw_text(&format!("{:02}:{:02}",self.hour as i32,(self.hour.fract()*60.0) as i32),w-174.0,91.0,16.0,WHITE);
  let weapons=["FISTS","PISTOL","SMG","SHOTGUN","RIFLE","SNIPER"];
  draw_text(&format!("{}  {}/{}",weapons[self.p.weapon.min(5)],self.p.ammo,self.p.reserve),w-230.0,h-22.0,20.0,WHITE);
  draw_text("WASD MOVE • ARROWS / MOUSE LOOK • E ENTER • P PHONE • M MAP • ESC MENU",w*0.5-300.0,h-7.0,12.0,Color::new(1.0,1.0,1.0,0.65));
  if self.minimap{
   let x=85.0;let y=82.0;
   draw_circle(x,y,62.0,Color::new(0.01,0.03,0.05,0.78));
   draw_circle_lines(x,y,62.0,2.0,WHITE);
   for i in 0..5{let v=-40.0+i as f32*20.0;draw_line(x+v,y-45.0,x+v,y+45.0,1.0,Color::new(0.5,0.6,0.65,0.28));draw_line(x-45.0,y+v,x+45.0,y+v,1.0,Color::new(0.5,0.6,0.65,0.28));}
   let px=x+(self.p.p.x-WORLD*0.5)*0.10;let py=y+(self.p.p.z-WORLD*0.5)*0.10;
   draw_circle(px,py,4.5,YELLOW);
  }
  if self.fps{draw_text(&format!("{} FPS",get_fps()),w-92.0,h-47.0,16.0,WHITE);}
  if self.p.stars>0{draw_text("POLICE SEARCH ACTIVE",w*0.5-105.0,24.0,16.0,RED);}
  if self.notice_t>0.0{let ww=(measure_text(&self.notice,None,18,1.0).width+30.0).min(w-24.0);draw_rectangle(w*0.5-ww*0.5,52.0,ww,30.0,Color::new(0.02,0.04,0.08,0.82));draw_text(&self.notice,w*0.5-ww*0.5+12.0,73.0,16.0,WHITE);}
 }
 fn title(&mut self){draw_rectangle(0.0,0.0,screen_width(),screen_height(),Color::new(0.01,0.02,0.06,0.72));draw_text("VEYRA",screen_width()*0.5-190.0,screen_height()*0.31,84.0,Color::from_rgba(255,93,153,255));draw_text("VICE",screen_width()*0.5+40.0,screen_height()*0.31,84.0,Color::from_rgba(89,217,244,255));draw_text("MIAMI-INSPIRED OPEN WORLD",screen_width()*0.5-162.0,screen_height()*0.39,22.0,WHITE);draw_text("NATIVE RUST EDITION",screen_width()*0.5-118.0,screen_height()*0.43,18.0,SKYBLUE);self.button(screen_width()*0.5-125.0,screen_height()*0.53,250.0,54.0,"NEW GAME");self.button(screen_width()*0.5-125.0,screen_height()*0.61,250.0,48.0,"CONTINUE");if is_key_pressed(KeyCode::Enter){self.start(true);}if is_mouse_button_pressed(MouseButton::Left){let(mx,my)=mouse_position();let cx=screen_width()*0.5;let cy=screen_height();if hit(mx,my,cx-125.0,cy*0.53,250.0,54.0){self.start(false);}else if hit(mx,my,cx-125.0,cy*0.61,250.0,48.0){self.start(true);}}}
 fn pause(&mut self){draw_rectangle(0.0,0.0,screen_width(),screen_height(),Color::new(0.01,0.02,0.06,0.8));draw_text("PAUSED",screen_width()*0.5-105.0,screen_height()*0.25,52.0,WHITE);let x=screen_width()*0.5-130.0;let y=screen_height()*0.34;self.button(x,y,260.0,46.0,"RESUME");self.button(x,y+58.0,260.0,46.0,"SAVE GAME");self.button(x,y+116.0,260.0,46.0,"MULTIPLAYER");self.button(x,y+174.0,260.0,46.0,"RETURN TO TITLE");self.button(x,y+232.0,260.0,46.0,if self.minimap{"MINIMAP ON"}else{"MINIMAP OFF"});if is_mouse_button_pressed(MouseButton::Left){let(mx,my)=mouse_position();if hit(mx,my,x,y,260.0,46.0){self.screen=Screen::Play;self.cursor(true);}else if hit(mx,my,x,y+58.0,260.0,46.0){self.save();self.say("Game saved.");}else if hit(mx,my,x,y+116.0,260.0,46.0){self.screen=Screen::Multi;}else if hit(mx,my,x,y+174.0,260.0,46.0){self.save();self.screen=Screen::Title;}else if hit(mx,my,x,y+232.0,260.0,46.0){self.minimap=!self.minimap;}}if is_key_pressed(KeyCode::Enter)||is_key_pressed(KeyCode::Escape){self.screen=Screen::Play;self.cursor(true);}}
 fn phone_draw(&mut self){
  draw_rectangle(0.0,0.0,screen_width(),screen_height(),Color::new(0.0,0.01,0.03,0.58));let x=screen_width()*0.5-178.0;let y=screen_height()*0.5-292.0;draw_rectangle(x-7.0,y-7.0,370.0,598.0,Color::from_rgba(29,38,53,255));draw_rectangle(x,y,356.0,584.0,Color::from_rgba(10,17,30,255));draw_rectangle(x+2.0,y+2.0,352.0,580.0,Color::from_rgba(18,31,51,255));draw_text("VEYRA NETWORK • 4G",x+20.0,y+28.0,14.0,SKYBLUE);draw_text("P CLOSE",x+270.0,y+28.0,13.0,WHITE);
  if self.phone==0{draw_text("VEYRA OS",x+18.0,y+82.0,30.0,WHITE);draw_text("CITY SERVICES / PERSONAL APPS",x+18.0,y+102.0,11.0,SKYBLUE);let labels=["POLICE","AMBULANCE","NEWS","WEATHER","CITY MAP","BANK","JOBS","GARAGE","RADIO","SETTINGS","MULTIPLAYER"];let s=[(92.0,270.0),(18.0,25.0),(92.0,323.0),(356.0,15.0),(240.0,270.0),(186.0,323.0),(106.0,199.0),(8.0,146.0),(517.0,269.0),(458.0,269.0),(618.0,15.0)];for i in 0..11{let cx=x+18.0+(i%3)as f32*108.0;let cy=y+120.0+(i/3)as f32*103.0;draw_rectangle(cx,cy,96.0,91.0,Color::new(0.25,0.37,0.54,0.55));self.sprite_draw(cx+22.0,cy+7.0,52.0,52.0,s[i].0,s[i].1,60.0,60.0);draw_text(labels[i],cx+7.0,cy+78.0,12.0,WHITE);}}
  else{let title=match self.phone{2=>"VEYRA NEWS",3=>"WEATHER SERVICE",5=>"VEYRA BANK",6=>"AMMUNATION",7=>"VEYRA MOTORS",9=>"PHONE SETTINGS",_=>"CITY SERVICES"};draw_text(title,x+18.0,y+82.0,25.0,WHITE);match self.phone{2=>{let n=["WATERFRONT PLAN APPROVED","POLICE INCREASE BRICKELL PATROLS","PORT ANNOUNCES NIGHT SHIPPING","BEACH WARNING LIFTED"];draw_text(n[self.news%4],x+18.0,y+145.0,16.0,WHITE);self.button(x+20.0,y+200.0,316.0,48.0,"NEXT HEADLINE");},3=>{draw_text(["CLEAR SKIES","LIGHT RAIN","HEAVY RAIN","OVERCAST"][self.weather as usize],x+18.0,y+145.0,18.0,WHITE);},5=>{draw_text(&format!("WALLET {}",self.p.cash),x+18.0,y+145.0,19.0,WHITE);draw_text(&format!("BANK {}",self.p.bank),x+18.0,y+178.0,19.0,WHITE);self.button(x+20.0,y+230.0,150.0,50.0,"DEPOSIT 100");self.button(x+186.0,y+230.0,150.0,50.0,"WITHDRAW 100");},6=>{self.button(x+20.0,y+220.0,316.0,50.0,"BUY AMMO 180");self.button(x+20.0,y+290.0,316.0,50.0,"HEALTH PACK 250");},7=>{self.button(x+20.0,y+205.0,150.0,50.0,"SPORTS CAR");self.button(x+186.0,y+205.0,150.0,50.0,"CITY SEDAN");},9=>{self.button(x+20.0,y+190.0,316.0,44.0,"CHANGE DRAW DISTANCE");self.button(x+20.0,y+246.0,316.0,44.0,if self.invert{"INVERT LOOK ON"}else{"INVERT LOOK OFF"});self.button(x+20.0,y+302.0,316.0,44.0,if self.fps{"FPS ON"}else{"FPS OFF"});},_=>{}}self.button(x+20.0,y+492.0,316.0,46.0,"BACK TO HOME");}
  if is_key_pressed(KeyCode::Escape)||is_key_pressed(KeyCode::P){self.screen=Screen::Play;self.cursor(true);}if is_mouse_button_pressed(MouseButton::Left){let(mx,my)=mouse_position();if mx>=x&&mx<=x+356.0&&my>=y&&my<=y+584.0{if my<y+66.0||my>y+488.0{if self.phone!=0{self.phone=0;}else{self.screen=Screen::Play;self.cursor(true);}}else{self.phone_click(mx,my,x,y);}}}
 }
 fn map_draw(&mut self){draw_rectangle(0.0,0.0,screen_width(),screen_height(),Color::new(0.01,0.02,0.04,0.96));draw_text("VEYRA CITY MAP",36.0,48.0,32.0,WHITE);let size=screen_height().min(screen_width()-90.0).min(640.0);let x=(screen_width()-size)*0.5;let y=(screen_height()-size)*0.5+15.0;draw_rectangle(x,y,size,size,Color::from_rgba(45,62,69,255));for i in 0..13{let v=i as f32/12.0*size;draw_line(x+v,y,x+v,y+size,5.0,Color::from_rgba(34,39,43,255));draw_line(x,y+v,x+size,y+v,5.0,Color::from_rgba(34,39,43,255));}for(n,wx,wz)in[("AIRPORT",710.0,160.0),("PORT",120.0,600.0),("HOSPITAL",330.0,525.0),("BANK",150.0,225.0),("PLAZA",420.0,420.0),("CLUB",510.0,348.0)]{let px=x+wx/WORLD*size;let py=y+wz/WORLD*size;draw_circle(px,py,5.0,YELLOW);draw_text(n,px+7.0,py-4.0,12.0,WHITE);}let px=x+self.p.p.x/WORLD*size;let py=y+self.p.p.z/WORLD*size;draw_circle(px,py,8.0,SKYBLUE);draw_circle_lines(px,py,12.0,2.0,WHITE);if is_key_pressed(KeyCode::Escape)||is_key_pressed(KeyCode::M){self.screen=Screen::Play;self.cursor(true);}}
 fn multi_draw(&mut self){draw_rectangle(0.0,0.0,screen_width(),screen_height(),Color::new(0.0,0.01,0.04,0.93));let x=screen_width()*0.5-260.0;let y=screen_height()*0.5-190.0;draw_rectangle(x,y,520.0,380.0,Color::from_rgba(18,29,47,255));draw_text("VEYRA MULTIPLAYER",x+24.0,y+48.0,32.0,WHITE);draw_text("Direct LAN • TCP 47822",x+24.0,y+78.0,16.0,SKYBLUE);self.button(x+24.0,y+105.0,220.0,48.0,"HOST GAME");self.button(x+276.0,y+105.0,220.0,48.0,"JOIN IP BELOW");draw_rectangle(x+24.0,y+174.0,472.0,44.0,Color::from_rgba(7,13,24,255));draw_text(&format!("IP: {}",self.ip),x+36.0,y+202.0,19.0,WHITE);draw_text(&self.net.status,x+24.0,y+252.0,15.0,GREEN);self.button(x+24.0,y+310.0,472.0,45.0,"RETURN TO GAME");if self.edit_ip{while let Some(c)=get_char_pressed(){if c.is_ascii_digit()||c=='.'{self.ip.push(c);}}if is_key_pressed(KeyCode::Backspace){self.ip.pop();}if is_key_pressed(KeyCode::Enter){self.edit_ip=false;self.net.join(self.ip.clone());}}if is_mouse_button_pressed(MouseButton::Left){let(mx,my)=mouse_position();if hit(mx,my,x+24.0,y+105.0,220.0,48.0){self.net.host();}else if hit(mx,my,x+276.0,y+105.0,220.0,48.0){self.net.join(self.ip.clone());}else if hit(mx,my,x+24.0,y+174.0,472.0,44.0){self.edit_ip=true;}else if hit(mx,my,x+24.0,y+310.0,472.0,45.0){self.screen=Screen::Play;self.cursor(true);}}if is_key_pressed(KeyCode::Escape){self.screen=Screen::Play;self.cursor(true);}}
 fn render(&mut self){
  let night=if self.hour<6.0{1.0}else if self.hour<8.0{(8.0-self.hour)/2.0}else if self.hour>19.0{((self.hour-19.0)/3.0).min(1.0)}else{0.0};
  if self.screen==Screen::Title{clear_background(Color::from_rgba(8,15,30,255));self.title();return;}
  clear_background(Color::new(0.18+0.28*(1.0-night),0.42+0.22*(1.0-night),0.65+0.16*(1.0-night),1.0));
  let p=self.p.p;
  let d=vec3(self.p.a.sin()*self.p.pitch.cos(),self.p.pitch.sin(),self.p.a.cos()*self.p.pitch.cos()).normalize();
  let cp=if self.p.car.is_some(){p-d*8.0+vec3(0.0,4.0,0.0)}else{p+vec3(0.0,if self.p.crouch{1.1}else{1.65},0.0)};
  set_camera(&Camera3D{position:cp,target:if self.p.car.is_some(){p+d*4.0}else{cp+d*60.0},up:vec3(0.0,1.0,0.0),fovy:if self.p.car.is_some(){68.0}else{76.0},..Default::default()});
  self.world_draw(night);self.entities(night);self.marker();set_default_camera();self.hud();
  match self.screen{Screen::Pause=>self.pause(),Screen::Phone=>self.phone_draw(),Screen::Map=>self.map_draw(),Screen::Multi=>self.multi_draw(),Screen::Title|Screen::Play=>{}}
 }
}
fn hit(mx:f32,my:f32,x:f32,y:f32,w:f32,h:f32)->bool{mx>=x&&mx<=x+w&&my>=y&&my<=y+h}
fn person(p:Vec3,_a:f32,k:PedKind,run:bool){
 let shirt=match k{PedKind::Civilian=>Color::from_rgba(51,140,170,255),PedKind::Gang=>Color::from_rgba(164,54,63,255),PedKind::Police=>Color::from_rgba(35,62,110,255)};
 let leg=if run{0.65}else{0.48};
 draw_cube(p+vec3(0.0,1.12,0.0),vec3(0.62,0.92,0.34),None,shirt);
 draw_sphere(p+vec3(0.0,1.75,0.0),0.29,None,Color::from_rgba(207,166,135,255));
 draw_cube(p+vec3(-0.17,leg*0.5,0.0),vec3(0.18,leg,0.18),None,Color::from_rgba(37,42,53,255));
 draw_cube(p+vec3(0.17,leg*0.5,0.0),vec3(0.18,leg,0.18),None,Color::from_rgba(37,42,53,255));
}
fn box_rot(c:Vec3,s:Vec3,a:f32,color:Color){let f=vec3(a.sin(),0.0,a.cos());let r=vec3(f.z,0.0,-f.x);draw_affine_parallelepiped(c-r*s.x*0.5-vec3(0.0,s.y*0.5,0.0)-f*s.z*0.5,r*s.x,vec3(0.0,s.y,0.0),f*s.z,None,color);}
fn draw_person(p:Vec3,a:f32,k:PedKind,run:bool){person(p,a,k,run);}
fn draw_car(c:&Car,occupied:bool,night:f32){let size=match c.kind{CarKind::Bus=>vec3(2.8,2.5,8.0),CarKind::Boat=>vec3(2.8,1.0,5.8),CarKind::Plane=>vec3(3.0,1.1,7.5),CarKind::Heli=>vec3(2.7,1.4,4.8),_=>vec3(2.0,0.85,4.4)};let paint=if c.wreck{Color::from_rgba(48,45,43,255)}else{c.color};box_rot(c.p+vec3(0.0,0.58,0.0),size,c.a,paint);if !matches!(c.kind,CarKind::Boat|CarKind::Plane|CarKind::Heli){box_rot(c.p+vec3(0.0,1.32,0.0),vec3(size.x*0.78,0.72,size.z*0.48),c.a,Color::from_rgba(61,104,129,255));let f=vec3(c.a.sin(),0.0,c.a.cos());let r=vec3(f.z,0.0,-f.x);for side in [-1.0,1.0]{for front in [-1.0,1.0]{draw_sphere(c.p+f*front*1.35+r*side*0.95+vec3(0.0,0.42,0.0),0.38,None,Color::from_rgba(19,21,24,255));}}}if c.kind==CarKind::Plane{box_rot(c.p+vec3(0.0,0.55,0.0),vec3(11.5,0.16,1.25),c.a,WHITE);}if c.kind==CarKind::Heli{box_rot(c.p+vec3(0.0,2.0,0.0),vec3(10.0,0.08,0.16),c.a,BLACK);}if c.kind==CarKind::Boat{box_rot(c.p+vec3(0.0,1.1,0.0),vec3(1.8,0.8,2.1),c.a,WHITE);}if c.kind==CarKind::Police||c.kind==CarKind::Ambulance{box_rot(c.p+vec3(0.0,1.9,0.0),vec3(1.05,0.18,0.48),c.a,if(get_time()*6.0)as i32%2==0{RED}else{BLUE});}if night>0.3{draw_sphere(c.p+vec3(c.a.sin(),0.65,c.a.cos())*(size.z*0.55),0.15,None,YELLOW);}if occupied{draw_text("YOU",0.0,0.0,15.0,SKYBLUE);}}
#[macroquad::main(conf)]
async fn main(){
 std::panic::set_hook(Box::new(|info|{
  let location=info.location().map(|l|format!("{}:{}:{}",l.file(),l.line(),l.column())).unwrap_or_else(||"unknown".to_owned());
  let message=if let Some(s)=info.payload().downcast_ref::<&str>(){(*s).to_owned()}else if let Some(s)=info.payload().downcast_ref::<String>(){s.clone()}else{"unknown panic payload".to_owned()};
  let _=fs::write("veyra_crash.log",format!("Veyra Vice native Rust crash\\nLocation: {location}\\nMessage: {message}\\n"));
 }));
 let mut game=Game::new();loop{let dt=get_frame_time().clamp(0.0,0.05);if game.screen==Screen::Play{game.update(dt);}else if game.screen==Screen::Title{if is_key_pressed(KeyCode::Enter){game.start(true);}}else if game.screen==Screen::Pause&&(is_key_pressed(KeyCode::Escape)||is_key_pressed(KeyCode::Enter)){game.screen=Screen::Play;game.cursor(true);}game.net.poll(game.p.p,game.p.a,dt);game.render();next_frame().await;}}
