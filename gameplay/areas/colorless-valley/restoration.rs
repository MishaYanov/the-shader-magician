// engine-script {"label":"Valley restoration","write_owner_transform":true,"receive_local_actions":false,"fields":[{"key":"x","kind":"number","label":"x","default":0,"min":-200,"max":200},{"key":"y","kind":"number","label":"y","default":0,"min":-200,"max":200},{"key":"z","kind":"number","label":"z","default":0,"min":-200,"max":200},{"key":"side","kind":"number","label":"side","default":0,"min":-200,"max":200},{"key":"index","kind":"number","label":"index","default":0,"min":-200,"max":200},{"key":"role","kind":"text","label":"Role","default":"surface","max_bytes":32}],"references":[{"key":"progress","label":"Chroma wave","requires":"entity"}]}
use engine_script_sdk::{Context, Script, export_script};

// Rotate around local Y. The mill's bearing aligns that axis with its shaft.
#[derive(Default)]
struct Rotor {
	elapsed: u32,
}
impl Rotor {
	fn drive(&mut self, c: &mut Context<'_>, enter: bool) {
		let Some(p) = c.reference_transform("progress") else {
			return;
		};
		let [radius, released, _] = p.position;
		if c.text("role") == Some("gate") {
			if radius >= 9.45 && self.elapsed < 75 {
				self.elapsed = if enter || radius >= 40.0 {
					75
				} else {
					self.elapsed + 1
				};
				let t = self.elapsed as f32 / 75.0;
				c.set_local_yaw(c.number("side").unwrap_or(1.0) * 1.48 * t * t * (3.0 - 2.0 * t));
			}
		} else if released >= 1.0 && radius >= 40.0 {
			self.elapsed = self.elapsed.wrapping_add(1);
			c.set_local_yaw(
				-(self.elapsed as f32 * c.step_seconds() * 0.56 % std::f32::consts::TAU),
			);
		}
	}
}
impl Script for Rotor {
	fn on_start(&mut self, c: &mut Context<'_>) {
		self.drive(c, true)
	}
	fn on_fixed_update(&mut self, c: &mut Context<'_>) {
		self.drive(c, false)
	}
	fn read_state(&mut self, b: &[u8]) -> Result<(), String> {
		if !b.is_empty() {
			self.elapsed = u32::from_le_bytes(b.try_into().map_err(|_| "Invalid rotor clock")?);
		}
		Ok(())
	}
	fn write_state(&self) -> Vec<u8> {
		self.elapsed.to_le_bytes().to_vec()
	}
}
export_script!(Rotor);
