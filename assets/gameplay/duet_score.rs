//! Shared clock for the mirror run, in real milliseconds. Track travel
//! slows only during the three handoffs. Contacts use this clock directly.

// True means the lower player jumps. Only the lower track has obstacles.
pub const PAIRS: [(i32, bool); 8] = [
    (3000, true),
    (6000, false),
    (10000, true),
    (13000, false),
    // Duck while Velora carries the original overhead, then clear
    // the spikes that appear as Lumina lights the lower track.
    (24500, false),
    (28500, true),
    (39000, true),
    (42000, false),
];

pub const BEATS: [i32; 3] = [17000, 34000, 46000];
pub const WINDOW: i32 = 1500;
pub const END: i32 = 48000;
pub const CLAMP: i32 = 1;
pub const FILM: i32 = 2;

// Let Null aim as soon as both shapes appear. On the return pass the
// spell comes from the other side. LMB erases left, RMB erases right.
pub const AIM_FROM: [i32; 2] = [14000, 31000];
pub const BLOCK_SIDE: [i32; 2] = [1, -1];
// A fresh click after the upper spell may be queued this far ahead of the beat.
pub const ERASE_BUFFER: i32 = 220;
pub const FLIGHT: i32 = 350;
pub const REPAIR: i32 = 1000;

fn ease(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}

// The leading slab drops, never the one bearing Null's weight. Stop the
// lower path and both feet on its lip before the descent. Only the upper
// magician keeps running. A failed cast rewinds inside this planted interval.
pub fn brace(t: f32) -> f32 {
    let (start, end) = if t < 12. { (7., 9.47) } else { (14., 21.) };
    ease((t - start + 0.32) / 0.32) * (1. - ease((t - end) / 0.28))
}

pub fn lower_x(t: f32, travel: f32, meet: f32) -> f32 {
    let planted = brace(t);
    let anchor = if t < 12. { 7. } else { 14. };
    let sway = (travel * 0.86).sin() * (1. - planted) + (anchor * 0.86_f32).sin() * planted;
    197. - 0.39 * sway * (1. - meet) + 2.44 * meet
}

pub fn sink(t: f32, repaired: bool) -> f32 {
    if t < 12. {
        ease((t - 7.) / 0.66) * (1. - ease((t - 8.) / 1.47))
    } else {
        let lift = if repaired { ease((t - 19.25) / 1.75) } else { 0. };
        ease((t - 14.) / 1.23) * (1. - lift)
    }
}

// Each upper input actually moves its object. Share the path across the script,
// native actor and projected target, even for simultaneous upper/lower presses.
pub const INVOKE: i32 = 240;

pub fn charge(armed: bool, remaining: i32) -> f32 {
    if armed { ease(1. - remaining as f32 / INVOKE as f32) } else { 0. }
}

pub fn prism(ms: i32, charged: f32, release: f32) -> [f32; 3] {
    let hum = (ms as f32 * 0.008).sin();
    let push = charged * (0.93 + 0.07 * hum);
    [
        200. - (1.50 - 0.46 * push) * (1. - release),
        2.75 - (2.13 - 1.22 * push) * (1. - release),
        -0.25,
    ]
}

pub fn flame(ms: i32, charged: f32, sent: bool, hand: [f32; 3]) -> [f32; 3] {
    let waiting = [201.48, 2.65, 0.48];
    let center = [200., 2.75, 0.];
    let (from, to, u) = if !sent {
        (hand, waiting, charged)
    } else if ms < 36500 {
        (waiting, center, ease((ms - 35780) as f32 / 720.))
    } else {
        (center, hand, ease((ms - 36500) as f32 / 900.))
    };
    let mut point = std::array::from_fn(|i| from[i] + (to[i] - from[i]) * u);
    point[1] += 1.08 * u * (1. - u);
    point
}

pub const fn shader(ms: i32) -> i32 {
    match ms {
        ..7000 => 1,  // Chroma paints the first outline.
        ..14000 => 2, // Textura inks the demonstration span.
        ..19000 => 3, // Terra pushes the prism against the clamp.
        ..23000 => 6, // Specula returns the stroke to the lower track.
        ..28000 => 5, // Velora lifts the original clear.
        ..31000 => 4, // Lumina reveals the film.
        ..42000 => 7, // Ignis crosses once the film is gone.
        _ => 0,       // An empty hand is the final offer.
    }
}
