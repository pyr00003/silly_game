use macroquad::prelude::*;

const GRAVITY: f32 = 192.0;
const JUMP_POWER: f32 = 150.0;
const SPEED: f32 = 100.0;

struct Cat {
    position: Vec2,
    velocity: Vec2,
    in_air: bool,
} // did u save the file? theres no ground it keep fallin the kity
// :(
struct item {
    position: vec2,
    name: string
}
impl item{
    fn new(x:f32, y:f32, Name1) -> Self{
        Self{
            position: Vec2::new(x,y),
            name: Name1
        }
    }
}

// im gonna make platforms

struct RectangleCollider {
    rect: Rect,
    color: Color,
}

impl RectangleCollider {
    fn new(rect: Rect, color: Color) -> Self {
        Self {
            rect,
            color
        }
    }

    fn draw(&self) {
        draw_rectangle(self.rect.x, self.rect.y, self.rect.w, self.rect.h, self.color)
    }
}

impl Cat {
    fn new(x: f32, y: f32) -> Self {
        Self {
            position: Vec2::new(x, y),
            velocity: Vec2::ZERO,
            in_air: false,
        }
    }

    fn update(&mut self, dt: f32) {
        self.velocity.y += GRAVITY * dt;
        self.position += self.velocity * dt;
        self.position.y = self.position.y.min(screen_height() - 20.0); // ground level wait mayne it falls too slow and theres a ground way below
        //the kitty fall too slow
        self.in_air = self.position.y < screen_height() - 20.0; // check if in air
//hi tarp 
        if !self.in_air { 
            self.velocity.y = 0.0; // stop falling when on the ground
        } // how abt now?
    } // i gotta figure out how to get this on my comptuer now it go little up in air and fall way too slow and it can double triple jump on air any amount
    // usually when you collab on a programming project, u use git
    // it will be a litte bit confusion to learn
    // we can just stick to live share for now. tru
    // it builds to target/debug/cat-sim.exe idk how to use git theres no ground and it keeps going down maybe cuz we never defined ground
    // or u can run with `cargo run`
    // if u build with `cargo build --release`, it will be in target/release/cat-sim.exe. 
    // we need a real cat i think
    // :qtcat:
    // wait did u save the file
    // cat jumping now its just going down forever
    fn jump(&mut self) { // oh yea. uh make a new shell, cuz this one is outdated. it wont have cargo command.
        if !self.in_air {
            self.velocity.y -= JUMP_POWER; // do `cd rust\cat-sim` u need to be in the same directory as the project
        }
    } // did u install rust-analyzer extensio no i cant run here cargo only works outside vscode for me i cant find the exe

    fn move_dir(&mut self, direction: f32) {
        self.velocity.x = direction * SPEED;
    }

    fn draw(&self) {
        draw_circle(self.position.x, self.position.y, 20.0, GRAY);
        draw_circle(self.position.x - 10.0, self.position.y - 10.0, 5.0, BLACK);
        draw_circle(self.position.x + 10.0, self.position.y - 10.0, 5.0, BLACK);
        draw_line(
            self.position.x - 10.0,
            self.position.y + 10.0,
            self.position.x + 10.0,
            self.position.y + 10.0,
            2.0,
            BLACK,
        );
    }
}

#[macroquad::main("Cat Simulator")]
async fn main() {
    let mut cat = Cat::new(screen_width() / 2.0, screen_height() / 2.0);
    let mut gun = Item::new(screen_width -100.0, screen_height()-100.0, "Gun")

    // ya it just loops ya
    loop { //whats let here
        let dt = get_frame_time();

        if is_key_pressed(KeyCode::Escape) {
            break;
        }

        // update
        if is_key_pressed(KeyCode::Space) {
            println!("Meow!"); 
            cat.jump();
        }

        let mut move_dir = 0.0;

        if is_key_down(KeyCode::A) {
            move_dir -= 1.0;
        }

        if is_key_down(KeyCode::D) {
            move_dir += 1.0;
        }

        cat.move_dir(move_dir);
        cat.update(dt);

        // draw
        clear_background(WHITE);

        draw_text("Cat Simulator!", 20.0, 40.0, 30.0, BLACK);

        // we need a cat
        cat.draw();
        next_frame().await
    }
}
