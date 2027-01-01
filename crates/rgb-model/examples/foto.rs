//! Fotos do modelo, para conferir: cargo run -p rgb-model --example foto -- saida.webp 1300 900 volta altura distancia x,y,z [porta] [marcada] [sem=a,b]
//! Com MODELO=<arquivo.bin>, mostra um modelo recém-assado sem trocar o do programa.
use rgb_model::{Camera, LAMP_NAMES, LAMPS, LEDS, Mood, PIECES, Scene, Seat, Viewer};

fn hue(h: f32) -> [f32; 3] {
    let f = |n: f32| (((h * 6.0 + n) % 6.0 - 3.0).abs() - 1.0).clamp(0.0, 1.0);
    [f(0.0), f(4.0), f(2.0)]
}

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let n = |i: usize, d: f32| a.get(i).and_then(|v| v.parse().ok()).unwrap_or(d);
    let began = std::time::Instant::now();
    let other = std::env::var("MODELO").ok().map(|f| std::fs::read(f).unwrap());
    let mut v = Viewer::new(other.as_deref().unwrap_or(include_bytes!("../../../assets/computador/modelo.bin"))).unwrap();
    println!("abriu em {:?}", began.elapsed());
    let (w, h) = (n(1, 1300.0) as u32, n(2, 900.0) as u32);
    let target: Vec<f32> = a.get(6).map(|t| t.split(',').map(|v| v.parse().unwrap()).collect()).unwrap_or(vec![0.0, 0.0, 215.0]);
    let mode = a.get(10).map_or("roxo", String::as_str);
    let mut leds = Box::new([[[0.0; 3]; LEDS]; LAMPS]);
    for (l, lamp) in leds.iter_mut().enumerate() {
        for (i, c) in lamp.iter_mut().enumerate() {
            let t = i as f32 / LEDS as f32;
            *c = match mode {
                "arco" => hue((t + l as f32 * 0.07) % 1.0),
                "apagado" => [0.0; 3],
                "um" => if l as f32 == n(11, 0.0) { [1.0, 0.4, 0.1] } else { [0.0; 3] },
                _ => hue(0.68 + 0.2 * (0.5 + 0.5 * (t * 6.283 + l as f32).sin())),
            };
        }
    }
    let mut moods = [Mood::default(); PIECES];
    let list = |i: usize| a.get(i).cloned().unwrap_or_default();
    for (i, p) in v.pieces().iter().enumerate() {
        if list(8).split(',').any(|m| m == p.name) { moods[i].marked = 1.0; }
        if list(9).split(',').any(|m| m == p.name) { moods[i].shown = 0.0; }
        // "so:a,b" mostra só estas.
        if let Some(only) = list(9).strip_prefix("so:") { moods[i].shown = f32::from(u8::from(only.split(',').any(|m| m == p.name))); }
    }
    // Com SOQUETE=alavanca,frente,tras,giro, mostra um momento do processador saindo de lá.
    let seat = std::env::var("SOQUETE").map_or(Seat { turn: f32::from(u8::from(list(9) == "so:processador")), ..Seat::default() }, |t| { let v: Vec<f32> = t.split(',').map(|v| v.parse().unwrap()).collect(); Seat { lever: v[0], front: v[1], back: v[2], turn: v[3] } });
    let scene = Scene { camera: Camera { target: [target[0], target[1], target[2]], around: n(3, 30.0), above: n(4, 15.0), distance: n(5, 1500.0) }, back: [0.137, 0.137, 0.145], leds: &leds, pieces: &moods, spin: 0.13, door: n(7, 0.0), alone: f32::from(u8::from(list(9).starts_with("so:"))), aside: 0.0, scale: 1.0, seat };
    let mut out = vec![[0; 3]; (w * h) as usize];
    v.draw(&scene, (w, h), &mut out).unwrap();
    let began = std::time::Instant::now();
    for _ in 0..50 { v.draw(&scene, (w, h), &mut out).unwrap(); }
    println!("quadro em {:?}", began.elapsed() / 50);
    let began = std::time::Instant::now();
    let hit = v.pick(&scene, (w, h), (w as f32 / 2.0, h as f32 / 2.0)).map(|i| v.pieces()[i].name.clone());
    println!("no meio: {hit:?} em {:?} ({} luminárias)", began.elapsed(), LAMP_NAMES.len());
    image_webp::WebPEncoder::new(std::fs::File::create(&a[0]).unwrap()).encode(out.as_flattened(), w, h, image_webp::ColorType::Rgb8).unwrap();
}
