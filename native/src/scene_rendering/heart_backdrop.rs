//! The eclipse, skyline and distant plants are layers of one painted backdrop.
use renderer::vulkan::RenderObject;
use runtime::{EntityKey, scene::Scene};

pub(super) fn clear_sky<'a>(scene: &'a Scene, objects: &mut [RenderObject<'a>]) {
    for name in ["heart-vault", "heart-spindle", "bank-heart-of-creation-1"] {
        let Some(backdrop) = EntityKey::new(name)
            .ok()
            .and_then(|key| scene.entity_by_key(&key))
            .and_then(|id| scene.get(id))
        else {
            continue;
        };
        for object in objects.iter_mut() {
            let Some(part) = backdrop
                .model()
                .parts()
                .iter()
                .find(|part| std::ptr::eq(part.mesh(), object.mesh()))
            else {
                continue;
            };
            // The visibility builders take ownership. Keep the original draw
            // so its camera culling, materials and index ranges survive.
            let placeholder = RenderObject::new(part.mesh(), part.material(), *object.transform());
            let original = std::mem::replace(object, placeholder);
            *object = original
                .with_directional_shadow_visibility(0)
                .with_local_shadow_visibility(0);
        }
    }
}
