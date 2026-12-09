//! Entity storage built on `hecs`, with stable engine-owned ids.

use crate::components::{EntityId, Name, Script, Sprite, Transform2D};
use crate::scene::EntityRecord;
use std::collections::HashMap;

/// Holds entities and their built-in components.
///
/// `hecs` owns the storage; this wrapper adds stable `u64` ids that survive
/// serialization and can cross the C ABI boundary.
pub struct World {
    inner: hecs::World,
    index: HashMap<u64, hecs::Entity>,
    next_id: u64,
}

impl Default for World {
    fn default() -> Self {
        Self::new()
    }
}

impl World {
    pub fn new() -> Self {
        Self {
            inner: hecs::World::new(),
            index: HashMap::new(),
            next_id: 1,
        }
    }

    pub fn spawn(&mut self, name: impl Into<String>) -> u64 {
        let id = self.next_id;
        self.next_id += 1;
        let entity = self
            .inner
            .spawn((EntityId(id), Name(name.into()), Transform2D::default()));
        self.index.insert(id, entity);
        id
    }

    pub fn despawn(&mut self, id: u64) -> bool {
        match self.index.remove(&id) {
            Some(entity) => self.inner.despawn(entity).is_ok(),
            None => false,
        }
    }

    pub fn contains(&self, id: u64) -> bool {
        self.index.contains_key(&id)
    }

    pub fn len(&self) -> usize {
        self.index.len()
    }

    pub fn is_empty(&self) -> bool {
        self.index.is_empty()
    }

    pub fn ids(&self) -> Vec<u64> {
        let mut ids: Vec<u64> = self.index.keys().copied().collect();
        ids.sort_unstable();
        ids
    }

    pub fn name(&self, id: u64) -> Option<String> {
        let entity = *self.index.get(&id)?;
        self.inner
            .get::<&Name>(entity)
            .ok()
            .map(|name| name.0.clone())
    }

    pub fn set_name(&mut self, id: u64, name: impl Into<String>) -> bool {
        let Some(entity) = self.index.get(&id).copied() else {
            return false;
        };
        self.inner.insert_one(entity, Name(name.into())).is_ok()
    }

    pub fn transform(&self, id: u64) -> Option<Transform2D> {
        let entity = *self.index.get(&id)?;
        self.inner.get::<&Transform2D>(entity).ok().map(|t| *t)
    }

    pub fn set_transform(&mut self, id: u64, transform: Transform2D) -> bool {
        let Some(entity) = self.index.get(&id).copied() else {
            return false;
        };
        self.inner.insert_one(entity, transform).is_ok()
    }

    pub fn sprite(&self, id: u64) -> Option<Sprite> {
        let entity = *self.index.get(&id)?;
        self.inner.get::<&Sprite>(entity).ok().map(|s| (*s).clone())
    }

    pub fn set_sprite(&mut self, id: u64, sprite: Option<Sprite>) -> bool {
        let Some(entity) = self.index.get(&id).copied() else {
            return false;
        };
        match sprite {
            Some(sprite) => self.inner.insert_one(entity, sprite).is_ok(),
            None => {
                let _ = self.inner.remove_one::<Sprite>(entity);
                true
            }
        }
    }

    pub fn script(&self, id: u64) -> Option<Script> {
        let entity = *self.index.get(&id)?;
        self.inner.get::<&Script>(entity).ok().map(|s| (*s).clone())
    }

    pub fn set_script(&mut self, id: u64, script: Option<Script>) -> bool {
        let Some(entity) = self.index.get(&id).copied() else {
            return false;
        };
        match script {
            Some(script) => self.inner.insert_one(entity, script).is_ok(),
            None => {
                let _ = self.inner.remove_one::<Script>(entity);
                true
            }
        }
    }

    pub fn records(&self) -> Vec<EntityRecord> {
        self.ids()
            .into_iter()
            .filter_map(|id| {
                Some(EntityRecord {
                    id,
                    name: self.name(id)?,
                    transform: self.transform(id)?,
                    sprite: self.sprite(id),
                    script: self.script(id),
                })
            })
            .collect()
    }

    pub fn clear(&mut self) {
        self.inner.clear();
        self.index.clear();
        self.next_id = 1;
    }

    pub fn load_records(&mut self, records: &[EntityRecord]) {
        self.clear();
        for record in records {
            let entity = self.inner.spawn((
                EntityId(record.id),
                Name(record.name.clone()),
                record.transform,
            ));
            if let Some(sprite) = &record.sprite {
                let _ = self.inner.insert_one(entity, sprite.clone());
            }
            if let Some(script) = &record.script {
                let _ = self.inner.insert_one(entity, script.clone());
            }
            self.index.insert(record.id, entity);
        }
        self.next_id = records.iter().map(|r| r.id).max().unwrap_or(0) + 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::math::{Color, Vec2};

    #[test]
    fn spawns_with_sequential_ids_and_default_transform() {
        let mut world = World::new();
        let first = world.spawn("Player");
        let second = world.spawn("Enemy");
        assert_eq!(first, 1);
        assert_eq!(second, 2);
        assert_eq!(world.len(), 2);
        assert_eq!(world.name(first).as_deref(), Some("Player"));
        assert_eq!(world.transform(first).unwrap(), Transform2D::default());
    }

    #[test]
    fn despawn_removes_entity() {
        let mut world = World::new();
        let id = world.spawn("Temp");
        assert!(world.despawn(id));
        assert!(!world.despawn(id));
        assert!(!world.contains(id));
        assert!(world.is_empty());
    }

    #[test]
    fn sprite_and_script_can_be_added_and_removed() {
        let mut world = World::new();
        let id = world.spawn("Actor");
        assert!(world.set_sprite(id, Some(Sprite::default())));
        assert!(world.sprite(id).is_some());
        assert!(world.set_sprite(id, None));
        assert!(world.sprite(id).is_none());

        let script = Script {
            assembly: "Game.dll".into(),
            type_name: "Game.Player".into(),
        };
        assert!(world.set_script(id, Some(script.clone())));
        assert_eq!(world.script(id), Some(script));
        assert!(world.set_script(id, None));
        assert!(world.script(id).is_none());
    }

    #[test]
    fn round_trips_through_records() {
        let mut world = World::new();
        let id = world.spawn("Player");
        world.set_transform(
            id,
            Transform2D {
                position: Vec2::new(4.0, 5.0),
                rotation: 0.5,
                scale: Vec2::new(2.0, 2.0),
            },
        );
        world.set_sprite(
            id,
            Some(Sprite {
                texture: "player.png".into(),
                size: Vec2::new(16.0, 16.0),
                layer: 3,
                color: Color::rgba(1.0, 0.5, 0.25, 1.0),
                visible: true,
            }),
        );
        let records = world.records();

        let mut restored = World::new();
        restored.load_records(&records);
        assert_eq!(restored.len(), 1);
        assert_eq!(restored.name(id).as_deref(), Some("Player"));
        assert_eq!(
            restored.transform(id).unwrap().position,
            Vec2::new(4.0, 5.0)
        );
        assert_eq!(restored.sprite(id).unwrap().texture, "player.png");

        let next = restored.spawn("Next");
        assert_eq!(next, id + 1);
    }

    #[test]
    fn ids_are_sorted() {
        let mut world = World::new();
        world.spawn("A");
        world.spawn("B");
        world.spawn("C");
        assert_eq!(world.ids(), vec![1, 2, 3]);
    }
}
