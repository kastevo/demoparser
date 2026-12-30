//! Map objects by class: doors, breakable props, the planted bomb, pings, and any other entity class
//! the parser has no output of its own for. Opt-in: see `Parser::with_objects`.

use crate::first_pass::prop_controller::split_weapon_prefix_from_prop_name;
use crate::first_pass::prop_controller::PropController;
use crate::second_pass::other_netmessages::Class;
use crate::second_pass::parser_settings::SecondPassParser;
use crate::second_pass::variants::Variant;

/// A class to return, and which of its props.
#[derive(Debug, Clone, PartialEq)]
pub struct WantedObject {
    /// The entity class, for example "CPropDoorRotating".
    pub class: String,
    /// Props without the class in front, for example "m_eDoorState". Ones the demo does not have are ignored.
    pub props: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObjectChange {
    Created,
    Updated,
    /// Destroyed or removed. The game reuses the entity id afterwards.
    Removed,
}

/// One object at one tick. Several can share a tick and are in the order of the demo: when a round
/// starts, the game removes an object and creates it again on the same tick.
#[derive(Debug, Clone, PartialEq)]
pub struct ObjectRecord {
    pub tick: i32,
    pub entity_id: i32,
    pub class: String,
    pub change: ObjectChange,
    /// What was set when it was created, or what changed. Empty when it was removed.
    pub props: Vec<(String, Variant)>,
}

/// A wanted class of this demo: its props that exist, with their prop ids.
#[derive(Debug, Clone)]
pub struct ObjectClass {
    props: Vec<(String, u32)>,
}

/// Per class id: what to return of it, or None.
pub fn object_classes(classes: &[Class], prop_controller: &PropController, wanted: &[WantedObject]) -> Vec<Option<ObjectClass>> {
    if wanted.is_empty() {
        return vec![];
    }
    let find = |class: &Class| {
        let wanted = wanted.iter().find(|w| w.class == class.name)?;
        let id = |prop: &String| {
            let name = split_weapon_prefix_from_prop_name(&format!("{}.{}", class.name, prop));
            Some((prop.clone(), *prop_controller.name_to_id.get(&name)?))
        };
        Some(ObjectClass {
            props: wanted.props.iter().filter_map(id).collect(),
        })
    };
    classes.iter().map(find).collect()
}

/// The prop ids that have to be decoded for these classes.
pub fn object_prop_ids(classes: &[Option<ObjectClass>]) -> Vec<u32> {
    classes.iter().flatten().flat_map(|class| class.props.iter().map(|(_, id)| *id)).collect()
}

impl<'a> SecondPassParser<'a> {
    fn object_class(&self, entity_id: i32) -> Option<&ObjectClass> {
        let entity = self.entities.get(entity_id as usize)?.as_ref()?;
        self.object_classes.get(entity.cls_id as usize)?.as_ref()
    }
    /// The wanted props of an object before an update. None for every other entity.
    pub fn object_before_update(&self, entity_id: i32) -> Option<Vec<Option<Variant>>> {
        let class = self.object_class(entity_id)?;
        let entity = self.entities.get(entity_id as usize)?.as_ref()?;
        Some(class.props.iter().map(|(_, id)| entity.props.get(id).cloned()).collect())
    }
    /// Records an object as it is now. `before` is empty when it was just created. An update that
    /// changed no wanted prop is not recorded.
    pub fn record_object(&mut self, entity_id: i32, change: ObjectChange, before: &[Option<Variant>]) {
        let Some(class) = self.object_class(entity_id) else { return };
        let Some(Some(entity)) = self.entities.get(entity_id as usize) else { return };
        let mut props = vec![];
        if change != ObjectChange::Removed {
            for (idx, (name, id)) in class.props.iter().enumerate() {
                let now = entity.props.get(id);
                if now != before.get(idx).and_then(|value| value.as_ref()) {
                    props.extend(now.map(|value| (name.clone(), value.clone())));
                }
            }
        }
        if change == ObjectChange::Updated && props.is_empty() {
            return;
        }
        let class = self.cls_by_id.get(entity.cls_id as usize).map(|class| class.name.clone());
        self.object_records.push(ObjectRecord {
            tick: self.tick,
            entity_id,
            class: class.unwrap_or_default(),
            change,
            props,
        });
    }
}
