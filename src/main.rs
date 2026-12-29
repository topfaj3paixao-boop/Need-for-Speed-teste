use macroquad::prelude::*;

// Cargo.toml -> [dependencies] macroquad = "0.4"

const LARGURA: f32 = 400.0;
const ALTURA: f32 = 600.0;
const CARRO_L: f32 = 50.0;
const CARRO_A: f32 = 90.0;
const FAIXA: f32 = LARGURA / 4.0;

fn config() -> Conf {
    Conf {
        window_title: "Jogo de Carro".to_owned(),
        window_width: LARGURA as i32,
        window_height: ALTURA as i32,
        window_resizable: false,
        ..Default::default()
    }
}

// Ajusta o desenho de 400x600 para qualquer tamanho de tela
fn ret(x: f32, y: f32, w: f32, h: f32, cor: Color) {
    let (sx, sy) = (screen_width() / LARGURA, screen_height() / ALTURA);
    draw_rectangle(x * sx, y * sy, w * sx, h * sy, cor);
}

fn texto(t: &str, x: f32, y: f32, tam: f32, cor: Color) {
    let (sx, sy) = (screen_width() / LARGURA, screen_height() / ALTURA);
    draw_text(t, x * sx, y * sy, tam * sx.min(sy), cor);
}

fn desenhar_carro(r: Rect, cor: Color) {
    // rodas
    for (dx, dy) in [(-6.0, 10.0), (r.w - 4.0, 10.0), (-6.0, 60.0), (r.w - 4.0, 60.0)] {
        ret(r.x + dx, r.y + dy, 10.0, 20.0, BLACK);
    }
    ret(r.x, r.y, r.w, r.h, cor);
    ret(r.x + 8.0, r.y + 22.0, r.w - 16.0, 18.0, SKYBLUE);
}

struct Jogo {
    jogador: Rect,
    inimigos: Vec<Rect>,
    tempo_spawn: f32,
    velocidade: f32,
    pontos: u32,
    estrada: f32,
    fim: bool,
}

impl Jogo {
    fn novo() -> Self {
        Jogo {
            jogador: Rect::new(FAIXA + 25.0, ALTURA - 110.0, CARRO_L, CARRO_A),
            inimigos: Vec::new(),
            tempo_spawn: 0.0,
            velocidade: 250.0,
            pontos: 0,
            estrada: 0.0,
            fim: false,
        }
    }

    fn atualizar(&mut self, dt: f32) {
        // No celular, o toque vale como clique do mouse
        let toque = is_mouse_button_down(MouseButton::Left);
        let na_esquerda = mouse_position().0 < screen_width() / 2.0;

        if is_key_down(KeyCode::Left) || is_key_down(KeyCode::A) || (toque && na_esquerda) {
            self.jogador.x -= 300.0 * dt;
        }
        if is_key_down(KeyCode::Right) || is_key_down(KeyCode::D) || (toque && !na_esquerda) {
            self.jogador.x += 300.0 * dt;
        }
        self.jogador.x = self.jogador.x.clamp(6.0, LARGURA - CARRO_L - 6.0);

        self.velocidade += 8.0 * dt;
        self.estrada = (self.estrada + self.velocidade * dt) % 80.0;

        self.tempo_spawn -= dt;
        if self.tempo_spawn <= 0.0 {
            let faixa = rand::gen_range(0, 4) as f32;
            let x = faixa * FAIXA + (FAIXA - CARRO_L) / 2.0;
            self.inimigos.push(Rect::new(x, -CARRO_A, CARRO_L, CARRO_A));
            self.tempo_spawn = 220.0 / self.velocidade;
        }

        for c in &mut self.inimigos {
            c.y += self.velocidade * dt;
            if c.overlaps(&self.jogador) {
                self.fim = true;
            }
        }

        let antes = self.inimigos.len();
        self.inimigos.retain(|c| c.y < ALTURA);
        self.pontos += (antes - self.inimigos.len()) as u32;
    }

    fn desenhar(&self) {
        clear_background(DARKGRAY);
        for i in 1..4 {
            let mut y = self.estrada - 80.0;
            while y < ALTURA {
                ret(i as f32 * FAIXA - 3.0, y, 6.0, 40.0, WHITE);
                y += 80.0;
            }
        }
        for c in &self.inimigos {
            desenhar_carro(*c, RED);
        }
        desenhar_carro(self.jogador, YELLOW);
        texto(&format!("Pontos: {}", self.pontos), 10.0, 30.0, 32.0, WHITE);

        if self.fim {
            ret(30.0, 240.0, 340.0, 110.0, BLACK);
            texto("BATEU!", 140.0, 285.0, 48.0, RED);
            texto("Toque ou ENTER para reiniciar", 50.0, 325.0, 24.0, WHITE);
        }
    }
}

#[macroquad::main(config)]
async fn main() {
    rand::srand(macroquad::miniquad::date::now() as u64);
    let mut jogo = Jogo::novo();

    loop {
        if !jogo.fim {
            jogo.atualizar(get_frame_time().min(0.05));
        } else if is_key_pressed(KeyCode::Enter) || is_mouse_button_pressed(MouseButton::Left) {
            jogo = Jogo::novo();
        }
        jogo.desenhar();
        next_frame().await;
    }
}
