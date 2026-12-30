use crate::first_pass::sendtables::Field;
use crate::first_pass::sendtables::Serializer;
use crate::first_pass::sendtables::ValueField;
use crate::maps::BUTTONMAP;
use crate::maps::CUSTOM_PLAYER_PROP_IDS;
use crate::maps::TYPEHM;
use crate::second_pass::collect_data::PropType;
use crate::second_pass::parser_settings::SpecialIDs;
use crate::second_pass::variants::Variant;
use ahash::AHashMap;
use std::collections::BTreeSet;

pub const PLAYER_ENTITY_HANDLE_MISSING: i32 = crate::entity_handle::INVALID_ENTITY_ID;
pub const SPECTATOR_TEAM_NUM: u32 = 1;
pub const BUTTONS_BASEID: u32 = 100000;
pub const NORMAL_PROP_BASEID: u32 = 1000;
pub const WEAPON_SKIN_NAME: u32 = 420420420;
pub const WEAPON_ORIGINGAL_OWNER_ID: u32 = 6942000;
pub const MY_WEAPONS_OFFSET: u32 = 500000;
pub const GRENADE_AMMO_ID: u32 = 1111111;
pub const FLASHBANG_AMMO_ID: u32 = 2222222;
pub const INVENTORY_ID: u32 = 100000000;
pub const IS_ALIVE_ID: u32 = 100000001;
pub const GAME_TIME_ID: u32 = 100000002;
pub const ENTITY_ID_ID: u32 = 100000003;
pub const VELOCITY_X_ID: u32 = 100000004;
pub const VELOCITY_Y_ID: u32 = 100000005;
pub const VELOCITY_Z_ID: u32 = 100000006;
pub const VELOCITY_ID: u32 = 100000007;
pub const USERID_ID: u32 = 100000008;
pub const AGENT_SKIN_ID: u32 = 100000009;
pub const WEAPON_NAME_ID: u32 = 100000010;
pub const YAW_ID: u32 = 100000111;
pub const PITCH_ID: u32 = 100000012;
pub const TICK_ID: u32 = 100000013;
pub const STEAMID_ID: u32 = 100000014;
pub const NAME_ID: u32 = 100000015;
pub const PLAYER_X_ID: u32 = 100000016;
pub const PLAYER_Y_ID: u32 = 100000017;
pub const PLAYER_Z_ID: u32 = 100000018;
pub const WEAPON_STICKERS_ID: u32 = 100000019;

pub const WEAPON_SKIN_ID: u32 = 10000000;
pub const WEAPON_PAINT_SEED: u32 = 10000001;
pub const WEAPON_FLOAT: u32 = 10000002;
pub const ITEM_PURCHASE_COUNT: u32 = 200000000;
pub const ITEM_PURCHASE_DEF_IDX: u32 = 300000000;
pub const ITEM_PURCHASE_COST: u32 = 400000000;
pub const ITEM_PURCHASE_HANDLE: u32 = 500000000;
pub const ITEM_PURCHASE_NEW_DEF_IDX: u32 = 600000000;
/// How many entries a player's sell-back list has. Its entries are the ITEM_PURCHASE_* ids of the same index.
pub const SELLBACK_COUNT: u32 = 700000000;
pub const FLATTENED_VEC_MAX_LEN: u32 = 100000;

pub const GLOVE_PAINT_ID: u32 = 20000000;
pub const GLOVE_PAINT_SEED: u32 = 20000001;
pub const GLOVE_PAINT_FLOAT: u32 = 20000002;
pub const GLOVE_SKIN: u32 = 20000003;

pub const USERCMD_VIEWANGLE_X: u32 = 100000022;
pub const USERCMD_VIEWANGLE_Y: u32 = 100000023;
pub const USERCMD_VIEWANGLE_Z: u32 = 100000024;
pub const USERCMD_FORWARDMOVE: u32 = 100000025;
pub const USERCMD_IMPULSE: u32 = 100000026;
pub const USERCMD_MOUSE_DX: u32 = 100000027;
pub const USERCMD_MOUSE_DY: u32 = 100000028;
pub const USERCMD_BUTTONSTATE_1: u32 = 100000029;
pub const USERCMD_BUTTONSTATE_2: u32 = 100000030;
pub const USERCMD_BUTTONSTATE_3: u32 = 100000031;
pub const USERCMD_CONSUMED_SERVER_ANGLE_CHANGES: u32 = 100000032;
pub const USERCMD_LEFTMOVE: u32 = 100000033;
pub const USERCMD_WEAPON_SELECT: u32 = 100000034;
pub const USERCMD_SUBTICK_MOVE_ANALOG_FORWARD_DELTA: u32 = 100000035;
pub const USERCMD_SUBTICK_MOVE_ANALOG_LEFT_DELTA: u32 = 100000036;
pub const USERCMD_SUBTICK_MOVE_BUTTON: u32 = 100000037;
pub const USERCMD_SUBTICK_MOVE_WHEN: u32 = 100000038;
pub const USERCMD_SUBTICK_LEFT_HAND_DESIRED: u32 = 100000039;

pub const USERCMD_ATTACK_START_HISTORY_INDEX_1: u32 = 100000040;
pub const USERCMD_ATTACK_START_HISTORY_INDEX_2: u32 = 100000041;
pub const USERCMD_ATTACK_START_HISTORY_INDEX_3: u32 = 100000042;
pub const USERCMD_BUTTONS_HELD: u32 = 100000043;
pub const USERCMD_BUTTONS_PRESSED: u32 = 100000044;
pub const USERCMD_BUTTONS_RELEASED: u32 = 100000045;

pub const USERCMD_INPUT_HISTORY_BASEID: u32 = 100001000;
pub const USERCMD_SUBTICK_MOVES_BASEID: u32 = 100001001;
pub const INPUT_HISTORY_X_OFFSET: u32 = 0;
pub const INPUT_HISTORY_Y_OFFSET: u32 = 1;
pub const INPUT_HISTORY_Z_OFFSET: u32 = 2;
pub const INPUT_HISTORY_RENDER_TICK_COUNT_OFFSET: u32 = 3;
pub const INPUT_HISTORY_RENDER_TICK_FRACTION_OFFSET: u32 = 4;
pub const INPUT_HISTORY_PLAYER_TICK_COUNT_OFFSET: u32 = 5;
pub const INPUT_HISTORY_PLAYER_TICK_FRACTION_OFFSET: u32 = 6;

pub const INVENTORY_AS_IDS_ID: u32 = 100100020;
pub const IS_AIRBORNE_ID: u32 = 100100021;
pub const GRENADE_TYPE_ID: u32 = 100100022;
pub const GRENADE_X: u32 = 100100023;
pub const GRENADE_Y: u32 = 100100024;
pub const GRENADE_Z: u32 = 100100025;
pub const INVENTORY_AS_IDS_BITMASK: u32 = 100100026;
/// Name of a weapon lying on the ground (parse_weapons)
pub const WEAPON_ENTITY_NAME_ID: u32 = 100100027;
pub const STAMINA_ID: u32 = 100100028;

#[derive(Clone, Debug)]
pub struct PropController {
    pub id: u32,
    pub wanted_player_props: Vec<String>,
    pub wanted_prop_ids: Vec<u32>,
    pub prop_infos: Vec<PropInfo>,
    pub name_to_id: AHashMap<String, u32>,
    pub id_to_name: AHashMap<u32, String>,
    pub special_ids: SpecialIDs,
    pub real_name_to_og_name: AHashMap<String, String>,
    pub name_to_special_id: AHashMap<String, u32>,
    pub wanted_other_props: Vec<String>,
    pub event_with_velocity: bool,
    pub needs_velocity: bool,
    pub wanted_prop_states: AHashMap<String, Variant>,
    pub wanted_prop_state_infos: Vec<WantedPropStateInfo>,
    pub parse_projectiles: bool,
    pub parse_weapons: bool,
    /// Keep whole arrays/vectors for wanted props (see ParserInputs::vector_props_as_lists)
    pub vector_props_as_lists: bool,
    /// The names that more than one field came to, and the name each of those fields has instead.
    pub shared_names: Vec<SharedName>,
    /// The names of the fields that have more than one value: an array, a vector, or a field of the
    /// structs in one. Asked for by its name, such a field gives the value that was sent last. "[2]"
    /// after the name gives the third one. The two cannot be asked for in one pass.
    pub list_names: BTreeSet<String>,
    /// Where the field behind each name is (Serializer::paths). See find_prop_name_paths.
    path_of_name: AHashMap<String, String>,
}

/// One of the fields that came to the same name.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct SharedName {
    /// "CCSPlayerPawn"
    pub class: String,
    /// The name without the class: "m_vecX"
    pub name: String,
    /// The name it has instead, without the class: "m_vecVelocity.m_vecX"
    pub path: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct PropInfo {
    pub id: u32,
    pub prop_type: PropType,
    pub prop_name: String,
    pub prop_friendly_name: String,
    pub is_player_prop: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct WantedPropStateInfo {
    pub base: PropInfo,
    pub wanted_prop_state: Variant,
}

pub enum PropCollectionType {
    Player,
    Rules,
    Team,
}

impl PropController {
    pub fn new(
        wanted_player_props: Vec<String>,
        wanted_other_props: Vec<String>,
        wanted_prop_states: AHashMap<String, Variant>,
        real_name_to_og_name: AHashMap<String, String>,
        needs_velocty: bool,
        wanted_events: &[String],
        parse_projectiles: bool,
        parse_weapons: bool,
        vector_props_as_lists: bool,
    ) -> Self {
        PropController {
            id: NORMAL_PROP_BASEID,
            wanted_player_props,
            wanted_prop_ids: vec![],
            prop_infos: vec![],
            name_to_id: AHashMap::default(),
            special_ids: SpecialIDs::new(),
            id_to_name: AHashMap::default(),
            name_to_special_id: AHashMap::default(),
            wanted_other_props,
            real_name_to_og_name,
            event_with_velocity: !wanted_events.is_empty() && needs_velocty,
            needs_velocity: needs_velocty,
            wanted_prop_states,
            wanted_prop_state_infos: vec![],
            parse_projectiles: parse_projectiles,
            parse_weapons: parse_weapons,
            vector_props_as_lists,
            shared_names: vec![],
            list_names: BTreeSet::new(),
            path_of_name: AHashMap::default(),
        }
    }

    pub fn set_custom_propinfos(&mut self) {
        // Early demos stored stamina directly on the pawn.
        self.special_ids.stamina = self.name_to_id
            .get("CCSPlayerPawn.CCSPlayer_MovementServices.m_flStamina")
            .or_else(|| self.name_to_id.get("CCSPlayerPawn.m_flStamina"))
            .copied();
        let button_names = BUTTONMAP.keys();
        let mut someid = BUTTONS_BASEID;
        let mut someid2 = BUTTONS_BASEID;
        for bn in button_names {
            if self.wanted_player_props.contains(&(bn.to_string())) {
                self.prop_infos.push(PropInfo {
                    id: someid,
                    prop_type: PropType::Button,
                    prop_name: bn.to_string(),
                    prop_friendly_name: bn.to_string(),
                    is_player_prop: true,
                });
                someid += 1;
            }
            if let Some(wanted_state) = self.wanted_prop_states.get(&(bn.to_string())) {
                self.wanted_prop_state_infos.push(WantedPropStateInfo {
                    base: PropInfo {
                        id: someid2,
                        prop_type: PropType::Button,
                        prop_name: bn.to_string(),
                        prop_friendly_name: bn.to_string(),
                        is_player_prop: true,
                    },
                    wanted_prop_state: wanted_state.clone(),
                });
                someid2 += 1;
            }
        }

        for (custom_prop_name, custom_prop_id) in CUSTOM_PLAYER_PROP_IDS.entries() {
            if self.wanted_player_props.contains(&(custom_prop_name.to_string())) {
                self.prop_infos.push(PropInfo {
                    id: *custom_prop_id,
                    prop_type: *TYPEHM.get(&custom_prop_name).unwrap_or(&PropType::Custom),
                    prop_name: custom_prop_name.to_string(),
                    prop_friendly_name: self
                        .real_name_to_og_name
                        .get(&custom_prop_name.to_string())
                        .unwrap_or(&custom_prop_name.to_string())
                        .to_string(),
                    is_player_prop: true,
                })
            }
            if let Some(wanted_state) = self.wanted_prop_states.get(&(custom_prop_name.to_string())) {
                self.wanted_prop_state_infos.push(WantedPropStateInfo {
                    base: PropInfo {
                        id: *custom_prop_id,
                        prop_type: *TYPEHM.get(&custom_prop_name).unwrap_or(&PropType::Custom),
                        prop_name: custom_prop_name.to_string(),
                        prop_friendly_name: self
                            .real_name_to_og_name
                            .get(&custom_prop_name.to_string())
                            .unwrap_or(&custom_prop_name.to_string())
                            .to_string(),
                        is_player_prop: true,
                    },
                    wanted_prop_state: wanted_state.clone(),
                })
            }
        }

        if self.wanted_player_props.contains(&("game_time".to_string())) {
            self.prop_infos.push(PropInfo {
                id: GAME_TIME_ID,
                prop_type: PropType::GameTime,
                prop_name: "game_time".to_string(),
                prop_friendly_name: "game_time".to_string(),
                is_player_prop: true,
            });
        }
        if self.wanted_player_props.contains(&("glove_paint_id".to_string())) {
            self.prop_infos.push(PropInfo {
                id: GLOVE_PAINT_ID,
                prop_type: PropType::Custom,
                prop_name: "glove_paint_id".to_string(),
                prop_friendly_name: "glove_paint_id".to_string(),
                is_player_prop: true,
            });
        }
        if self.wanted_player_props.contains(&("glove_paint_seed".to_string())) {
            self.prop_infos.push(PropInfo {
                id: GLOVE_PAINT_SEED,
                prop_type: PropType::Custom,
                prop_name: "glove_paint_seed".to_string(),
                prop_friendly_name: "glove_paint_seed".to_string(),
                is_player_prop: true,
            });
        }
        if self.wanted_player_props.contains(&("glove_paint_float".to_string())) {
            self.prop_infos.push(PropInfo {
                id: GLOVE_PAINT_FLOAT,
                prop_type: PropType::Custom,
                prop_name: "glove_paint_float".to_string(),
                prop_friendly_name: "glove_paint_float".to_string(),
                is_player_prop: true,
            });
        }

        if let Some(wanted_state) = self.wanted_prop_states.get(&("game_time".to_string())) {
            self.wanted_prop_state_infos.push(WantedPropStateInfo {
                base: PropInfo {
                    id: GAME_TIME_ID,
                    prop_type: PropType::GameTime,
                    prop_name: "game_time".to_string(),
                    prop_friendly_name: "game_time".to_string(),
                    is_player_prop: true,
                },
                wanted_prop_state: wanted_state.clone(),
            });
        }

        // Can also be non-player prop
        if self.wanted_other_props.contains(&("game_time".to_string())) {
            self.prop_infos.push(PropInfo {
                id: GAME_TIME_ID,
                prop_type: PropType::GameTime,
                prop_name: "game_time".to_string(),
                prop_friendly_name: "game_time".to_string(),
                is_player_prop: false,
            });
        }
        // Parse grenades specific
        if self.parse_projectiles {
            self.prop_infos.push(PropInfo {
                id: GRENADE_TYPE_ID,
                prop_type: PropType::Tick,
                prop_name: "grenade_type".to_string(),
                prop_friendly_name: "grenade_type".to_string(),
                is_player_prop: true,
            });
            self.prop_infos.push(PropInfo {
                id: ENTITY_ID_ID,
                prop_type: PropType::Custom,
                prop_name: "grenade_entity_id".to_string(),
                prop_friendly_name: "grenade_entity_id".to_string(),
                is_player_prop: true,
            });
            self.prop_infos.push(PropInfo {
                id: GRENADE_X,
                prop_type: PropType::Custom,
                prop_name: "x".to_string(),
                prop_friendly_name: "x".to_string(),
                is_player_prop: true,
            });
            self.prop_infos.push(PropInfo {
                id: GRENADE_Y,
                prop_type: PropType::Custom,
                prop_name: "y".to_string(),
                prop_friendly_name: "y".to_string(),
                is_player_prop: true,
            });
            self.prop_infos.push(PropInfo {
                id: GRENADE_Z,
                prop_type: PropType::Custom,
                prop_name: "z".to_string(),
                prop_friendly_name: "z".to_string(),
                is_player_prop: true,
            });
        }
        // Weapons on the ground specific
        if self.parse_weapons {
            self.prop_infos.push(PropInfo {
                id: ENTITY_ID_ID,
                prop_type: PropType::Custom,
                prop_name: "entity_id".to_string(),
                prop_friendly_name: "entity_id".to_string(),
                is_player_prop: true,
            });
            self.prop_infos.push(PropInfo {
                id: WEAPON_ENTITY_NAME_ID,
                prop_type: PropType::Custom,
                prop_name: "weapon".to_string(),
                prop_friendly_name: "weapon".to_string(),
                is_player_prop: true,
            });
            for (id, name) in [(GRENADE_X, "x"), (GRENADE_Y, "y"), (GRENADE_Z, "z")] {
                self.prop_infos.push(PropInfo {
                    id,
                    prop_type: PropType::Custom,
                    prop_name: name.to_string(),
                    prop_friendly_name: name.to_string(),
                    is_player_prop: true,
                });
            }
        }
        self.prop_infos.push(PropInfo {
            id: TICK_ID,
            prop_type: PropType::Tick,
            prop_name: "tick".to_string(),
            prop_friendly_name: "tick".to_string(),
            is_player_prop: true,
        });
        self.prop_infos.push(PropInfo {
            id: STEAMID_ID,
            prop_type: PropType::Steamid,
            prop_name: "steamid".to_string(),
            prop_friendly_name: "steamid".to_string(),
            is_player_prop: true,
        });
        self.prop_infos.push(PropInfo {
            id: NAME_ID,
            prop_type: PropType::Name,
            prop_name: "name".to_string(),
            prop_friendly_name: "name".to_string(),
            is_player_prop: true,
        });
    }
    /// Gives every field of a class its name and its prop id.
    ///
    /// A name is the class, the types of the structs on the way and the field's own name. Two
    /// fields can come to the same name: the pawn's m_vecVelocity and m_vecViewOffset both have an
    /// m_vecX. With one id, one would overwrite the other. Then each is named by where it is
    /// instead ("CCSPlayerPawn.m_vecVelocity.m_vecX"), and the name they shared is gone, so that
    /// nobody can read a mix of the two.
    pub fn find_prop_name_paths(&mut self, ser: &mut Serializer) {
        // Every prop name starts with the class (root serializer) name, and that first segment
        // alone decides whether the props are weapon/grenade props: work it out once per class.
        let grenade_or_weapon = is_grenade_or_weapon(&ser.name);
        let shared = self.find_shared_names(ser, grenade_or_weapon);
        // One name buffer for the whole traversal: segments are pushed and truncated instead of
        // building a new String per field.
        let (mut name, mut path) = (ser.name.clone(), String::new());
        let class = ser.name.clone();
        traverse_fields(ser, &mut name, &mut path, 0, None, &mut |name, path, f| match shared.get(path) {
            Some(shared_name) if shared_name == name => self.handle_prop(&format!("{class}.{path}"), f, grenade_or_weapon),
            _ => self.handle_prop(name, f, grenade_or_weapon),
        });
    }

    /// The fields that cannot have their usual name, because another field has it: that name, by
    /// where the field is. The other field is in the same class, or in another weapon or grenade
    /// class, because those share their names.
    fn find_shared_names(&mut self, ser: &mut Serializer, grenade_or_weapon: bool) -> AHashMap<String, String> {
        let mut names: AHashMap<String, String> = AHashMap::default();
        let mut lists = vec![];
        let (mut name, mut path) = (ser.name.clone(), String::new());
        // A field in a vector of structs comes by twice, and the last name is the one it keeps.
        traverse_fields(ser, &mut name, &mut path, 0, None, &mut |name, path, f| {
            names.insert(path.to_string(), name.to_string());
            if f.vec_depth.is_some() {
                lists.push(path.to_string());
            }
        });
        let name_of_list: Vec<_> = lists.iter().map(|path| (path, names[path].clone())).collect();
        names.retain(|_, name| !has_ids_of_its_own(name));
        let mut fields_with_name: AHashMap<&str, u32> = AHashMap::default();
        for name in names.values() {
            *fields_with_name.entry(name).or_default() += 1;
        }
        let mut shared = AHashMap::default();
        for (path, name) in &names {
            let general_name = if grenade_or_weapon { strip_class_prefix(name) } else { name };
            let is_free = self.path_of_name.get(general_name).map_or(true, |other| other == path);
            if fields_with_name[name.as_str()] > 1 || !is_free {
                shared.insert(path.clone(), name.clone());
            } else {
                self.path_of_name.insert(general_name.to_string(), path.clone());
            }
        }
        let before = self.shared_names.len();
        self.shared_names.extend(shared.iter().map(|(path, name)| SharedName {
            class: ser.name.clone(),
            name: strip_class_prefix(name).to_string(),
            path: path.clone(),
        }));
        // In the same order every time.
        self.shared_names[before..].sort();
        for (path, name) in name_of_list {
            let name = if shared.contains_key(path) { format!("{}.{path}", ser.name) } else { name };
            let name = if grenade_or_weapon { strip_class_prefix(&name) } else { &name };
            self.list_names.insert(name.to_string());
        }
        shared
    }
    fn set_id(&mut self, weap_prop: &str, f: &mut ValueField, is_grenade_or_weapon: bool) {
        match self.name_to_id.get(weap_prop) {
            // If we already have an id for prop of same name then use that id.
            // Mainly for weapon props. For example CAK47.m_iClip1 and CWeaponSCAR20.m_iClip1
            // are the "same" prop. (they have same path and we want to refer to it with one id not ~20)
            // id_to_name[id] already holds this name: ids are only handed out in the None arm.
            Some(&id) => {
                f.prop_id = id;
                self.set_special_ids(weap_prop, is_grenade_or_weapon, id);
            }
            None => {
                self.name_to_id.insert(weap_prop.to_string(), self.id);
                self.id_to_name.insert(self.id, weap_prop.to_string());
                f.prop_id = self.id as u32;
                self.set_special_ids(&weap_prop, is_grenade_or_weapon, self.id);
            }
        }
    }

    /// `prop_name` is the name with the class prefix already stripped for weapon/grenade props.
    fn insert_propinfo(&mut self, prop_name: &str, grenade_or_weapon: bool, f: &mut ValueField) {
        let mut prefix_type = match prop_name.split(".").next() {
            Some("CCSGameRulesProxy") => Some(PropType::Rules),
            Some("CCSTeam") => Some(PropType::Team),
            Some("CCSPlayerPawn") => Some(PropType::Player),
            Some("CCSPlayerController") => Some(PropType::Controller),
            _ => None,
        };

        if grenade_or_weapon {
            prefix_type = Some(PropType::Weapon);
        }

        // If any custom mapping found use that one
        if let Some(mapping) = TYPEHM.get(&prop_name) {
            prefix_type = Some(*mapping);
        }

        // The name it was asked for by: with the element, if only one was.
        let asked_name = match f.only_element {
            Some(element) => format!("{prop_name}[{element}]"),
            None => prop_name.to_string(),
        };

        if let Some(prop_type) = prefix_type {
            if self.wanted_player_props.contains(&asked_name) {
                self.prop_infos.push(PropInfo {
                    id: f.prop_id as u32,
                    prop_type: prop_type,
                    prop_name: asked_name.clone(),
                    prop_friendly_name: self
                        .real_name_to_og_name
                        .get(&asked_name)
                        .unwrap_or(&asked_name)
                        .to_string(),
                    is_player_prop: true,
                });
            }
            if self.wanted_other_props.contains(&asked_name) {
                self.prop_infos.push(PropInfo {
                    id: f.prop_id as u32,
                    prop_type: prop_type,
                    prop_name: asked_name.clone(),
                    prop_friendly_name: self
                        .real_name_to_og_name
                        .get(&asked_name)
                        .unwrap_or(&asked_name)
                        .to_string(),
                    is_player_prop: false,
                })
            }
            if let Some(wanted_state) = self.wanted_prop_states.get(&asked_name) {
                self.wanted_prop_state_infos.push(WantedPropStateInfo {
                    base: PropInfo {
                        id: f.prop_id as u32,
                        prop_type: prop_type,
                        prop_name: asked_name.clone(),
                        prop_friendly_name: self
                            .real_name_to_og_name
                            .get(&asked_name)
                            .unwrap_or(&asked_name)
                            .to_string(),
                        is_player_prop: true,
                    },
                    wanted_prop_state: wanted_state.clone(),
                });
            }
        }
    }
    /// The element that was asked for, of a field that is a list: "m_pReserveAmmo[0]".
    fn wanted_element(&self, prop_name: &str) -> Option<u32> {
        let element = |wanted: &String| wanted.strip_prefix(prop_name)?.strip_prefix('[')?.strip_suffix(']')?.parse().ok();
        let asked = self.wanted_player_props.iter().chain(&self.wanted_other_props);
        asked.chain(self.wanted_prop_states.keys()).find_map(element)
    }
    /// `grenade_or_weapon` is `is_grenade_or_weapon(full_name)`, computed once per class.
    pub fn handle_prop(&mut self, full_name: &str, f: &mut ValueField, grenade_or_weapon: bool) {
        f.full_name.clear();
        f.full_name.push_str(full_name);

        // Weapon and grenade props drop the class prefix: CAK47.m_iClip1 => m_iClip1
        let prop_name = if grenade_or_weapon { strip_class_prefix(full_name) } else { full_name };

        let prop_already_exists = self.name_to_id.contains_key(prop_name);
        self.set_id(prop_name, f, grenade_or_weapon);

        f.only_element = f.vec_depth.and_then(|_| self.wanted_element(prop_name));
        if !prop_already_exists {
            self.insert_propinfo(prop_name, grenade_or_weapon, f);
        }
        f.should_parse = true;
        // Elements of an array/vector share one prop id and overwrite each other, so by
        // default only the last written element survives. For props the user asked for keep
        // the whole list (Variant::List). Props with their own flattening below are excluded.
        let id_before_overrides = f.prop_id;
        f.collect_vec = self.vector_props_as_lists
            && f.vec_depth.is_some()
            && (self.wanted_other_props.iter().any(|p| p == prop_name) || self.wanted_player_props.iter().any(|p| p == prop_name));

        match full_name {
            "CCSPlayerPawn.CCSPlayer_WeaponServices.m_hMyWeapons" => f.prop_id = MY_WEAPONS_OFFSET,
            "CCSPlayerPawn.CCSPlayer_ActionTrackingServices.WeaponPurchaseCount_t.m_nCount" => f.prop_id = ITEM_PURCHASE_COUNT,
            "CCSPlayerPawn.CCSPlayer_BuyServices.SellbackPurchaseEntry_t.m_unDefIdx" => f.prop_id = ITEM_PURCHASE_DEF_IDX,
            "CCSPlayerPawn.CCSPlayer_BuyServices.SellbackPurchaseEntry_t.m_nCost" => f.prop_id = ITEM_PURCHASE_COST,
            "CCSPlayerPawn.CCSPlayer_ActionTrackingServices.WeaponPurchaseCount_t.m_nItemDefIndex" => f.prop_id = ITEM_PURCHASE_NEW_DEF_IDX,
            "CCSPlayerPawn.CCSPlayer_BuyServices.SellbackPurchaseEntry_t.m_hItem" => f.prop_id = ITEM_PURCHASE_HANDLE,
            "CCSPlayerPawn.CCSPlayer_WeaponServices.m_iAmmo" => f.prop_id = GRENADE_AMMO_ID,
            _ => {
                if prop_name.contains("CEconItemAttribute.m_iRawValue32") {
                    f.prop_id = if full_name.starts_with("CCSPlayerPawn") { GLOVE_PAINT_ID } else { WEAPON_SKIN_ID };
                }
            }
        }
        if f.prop_id != id_before_overrides {
            f.collect_vec = false;
        }
        self.id += 1;
    }

    fn set_special_ids(&mut self, name: &str, is_grenade_or_weapon: bool, id: u32) {
        if is_grenade_or_weapon {
            match name {
                "m_bIsIncGrenade" => self.special_ids.is_incendiary_grenade = Some(id),
                "m_hOwnerEntity" => self.special_ids.h_owner_entity = Some(id),
                "m_hPrevOwner" => self.special_ids.weapon_prev_owner = Some(id),
                "m_nOwnerId" => self.special_ids.grenade_owner_id = Some(id),
                "CBodyComponentBaseAnimGraph.m_vecX" => self.special_ids.m_vec_x_grenade = Some(id),
                "CBodyComponentBaseAnimGraph.m_vecY" => self.special_ids.m_vec_y_grenade = Some(id),
                "CBodyComponentBaseAnimGraph.m_vecZ" => self.special_ids.m_vec_z_grenade = Some(id),
                "CBodyComponentBaseAnimGraph.m_cellX" => self.special_ids.m_cell_x_grenade = Some(id),
                "CBodyComponentBaseAnimGraph.m_cellY" => self.special_ids.m_cell_y_grenade = Some(id),
                "CBodyComponentBaseAnimGraph.m_cellZ" => self.special_ids.m_cell_z_grenade = Some(id),
                "m_iItemDefinitionIndex" => self.special_ids.item_def = Some(id),
                "m_OriginalOwnerXuidLow" => self.special_ids.orig_own_low = Some(id),
                "m_OriginalOwnerXuidHigh" => self.special_ids.orig_own_high = Some(id),
                "m_szCustomName" => self.special_ids.custom_name = Some(id),
                _ => {}
            };
        } else {
            match name {
                "CCSGameRulesProxy.CCSGameRules.m_nRoundStartCount" => self.special_ids.round_start_count = Some(id),
                "CCSGameRulesProxy.CCSGameRules.m_nRoundEndCount" => self.special_ids.round_end_count = Some(id),
                "CCSGameRulesProxy.CCSGameRules.m_nMatchEndCount" => self.special_ids.match_end_count = Some(id),
                "CCSGameRulesProxy.CCSGameRules.m_eRoundWinReason" => self.special_ids.round_win_reason = Some(id),
                "CCSGameRulesProxy.CCSGameRules.m_totalRoundsPlayed" => self.special_ids.total_rounds_played = Some(id),
                "CCSTeam.m_iTeamNum" => self.special_ids.team_team_num = Some(id),
                "CCSPlayerPawn.m_iTeamNum" => self.special_ids.player_team_pointer = Some(id),
                "CBasePlayerWeapon.m_nOwnerId" => self.special_ids.weapon_owner_pointer = Some(id),
                "CCSPlayerController.m_iTeamNum" => self.special_ids.teamnum = Some(id),
                "CCSPlayerController.m_iszPlayerName" => self.special_ids.player_name = Some(id),
                "CCSPlayerController.m_steamID" => self.special_ids.steamid = Some(id),
                "CCSPlayerController.m_hPlayerPawn" => self.special_ids.player_pawn = Some(id),
                "CCSPlayerController.CCSPlayerController_InGameMoneyServices.m_iAccount" => self.special_ids.balance = Some(id),
                "CCSPlayerController.CCSPlayerController_InGameMoneyServices.m_iCashSpentThisRound" => self.special_ids.cash_spent_this_round = Some(id),
                "CCSPlayerController.m_iPawnLifetimeStart" => self.special_ids.pawn_lifetime_start = Some(id),
                "CCSPlayerPawn.CBodyComponentBaseAnimGraph.m_cellX" => self.special_ids.cell_x_player = Some(id),
                "CCSPlayerPawn.CCSPlayer_MovementServices.m_nButtonDownMaskPrev" => self.special_ids.buttons = Some(id),
                "CCSPlayerPawn.CBodyComponentBaseAnimGraph.m_vecX" => self.special_ids.cell_x_offset_player = Some(id),
                "CCSPlayerPawn.CBodyComponentBaseAnimGraph.m_cellY" => self.special_ids.cell_y_player = Some(id),
                "CCSPlayerPawn.m_angEyeAngles" => self.special_ids.eye_angles = Some(id),
                "CCSPlayerPawn.CBodyComponentBaseAnimGraph.m_vecY" => self.special_ids.cell_y_offset_player = Some(id),
                "CCSPlayerPawn.CBodyComponentBaseAnimGraph.m_cellZ" => self.special_ids.cell_z_player = Some(id),
                "CCSPlayerPawn.CBodyComponentBaseAnimGraph.m_vecZ" => self.special_ids.cell_z_offset_player = Some(id),
                "CCSPlayerPawn.CCSPlayer_WeaponServices.m_hActiveWeapon" => self.special_ids.active_weapon = Some(id),
                "CCSPlayerPawn.m_lifeState" => self.special_ids.life_state = Some(id),
                "CCSPlayerController.m_nPawnCharacterDefIndex" => self.special_ids.agent_skin_idx = Some(id),
                "CCSPlayerPawn.m_bInBuyZone" => self.special_ids.in_buy_zone = Some(id),
                "CCSPlayerPawn.m_hGroundEntity" => self.special_ids.is_airborn = Some(id),
                _ => {}
            };
        }
    }
}

/// Walks the values of a serializer, and hands each to `visit` with its name and where it is.
/// `name` and `path` hold those of the serializer being walked and are restored before returning;
/// `depth` is the length of the field path to it. `list_depth` is where the path has the index of the
/// element, when the serializer is one of those in a vector.
fn traverse_fields(
    ser: &mut Serializer,
    name: &mut String,
    path: &mut String,
    depth: usize,
    list_depth: Option<u8>,
    visit: &mut dyn FnMut(&str, &str, &mut ValueField),
) {
    let (name_len, parent_len) = (name.len(), path.len());
    // Field path of the current field: the parent's path plus its index.
    let path_len = depth + 1;
    for (f, segment) in ser.fields.iter_mut().zip(&ser.paths) {
        push_segment(path, segment);
        match f {
            Field::Value(x) => {
                x.vec_depth = list_depth;
                push_segment(name, &x.name);
                visit(name, path, x);
            }
            Field::Serializer(ser) => {
                push_segment(name, &ser.serializer.name);
                traverse_fields(&mut ser.serializer, name, path, path_len, list_depth, visit);
            }
            Field::Pointer(ser) => {
                push_segment(name, &ser.serializer.name);
                traverse_fields(&mut ser.serializer, name, path, path_len, list_depth, visit);
            }
            Field::Array(ser) => {
                let is_bytes = ser.element_base == "uint8";
                if let Field::Value(v) = ser.field_enum.as_mut() {
                    // Element index sits right after the array field in the path
                    v.vec_depth = Some(path_len as u8);
                    v.vec_bytes = is_bytes;
                    push_segment(name, &v.name);
                    visit(name, path, v);
                }
            }
            Field::Vector(x) => {
                let is_bytes = x.element_base == "uint8";
                if name == "CCSPlayerPawn.CCSPlayer_BuyServices" {
                    if let Field::Serializer(s) = x.field_enum.as_ref() {
                        x.count_id = (s.serializer.name == "SellbackPurchaseEntry_t").then_some(SELLBACK_COUNT);
                    }
                }
                if let Ok(inner) = f.get_inner_mut(0) {
                    match inner {
                        Field::Serializer(s) => {
                            let vector_len = path.len();
                            for (f, segment) in s.serializer.fields.iter_mut().zip(&s.serializer.paths) {
                                if let Field::Value(v) = f {
                                    v.vec_depth = Some(path_len as u8);
                                    push_segment(name, &v.name);
                                    push_segment(path, segment);
                                    visit(name, path, v);
                                    name.truncate(name_len);
                                    path.truncate(vector_len);
                                }
                            }
                            // Same fields again, named through the inner serializer and
                            // with the parent's path (not including this vector's index).
                            push_segment(name, &s.serializer.name);
                            traverse_fields(&mut s.serializer, name, path, depth, Some(path_len as u8), visit);
                        }
                        Field::Value(x) => {
                            x.vec_depth = Some(path_len as u8);
                            x.vec_bytes = is_bytes;
                            push_segment(name, &x.name);
                            visit(name, path, x);
                        }
                        _ => {}
                    }
                }
            }
            _ => {}
        }
        name.truncate(name_len);
        path.truncate(parent_len);
    }
}

/// Props that handle_prop gives ids of their own and get_propinfo tells apart by their place in
/// the field path. They keep the name they have.
fn has_ids_of_its_own(name: &str) -> bool {
    name.contains("CEconItemAttribute.m_iRawValue32") || name.contains(".WeaponPurchaseCount_t.")
}

fn push_segment(name: &mut String, segment: &str) {
    if !name.is_empty() {
        name.push('.');
    }
    name.push_str(segment);
}

/// Name without its first dotted segment (the class): CAK47.m_iClip1 => m_iClip1.
/// A name without a dot gives "".
fn strip_class_prefix(full_name: &str) -> &str {
    match full_name.find('.') {
        Some(i) => &full_name[i + 1..],
        None => "",
    }
}

pub fn split_weapon_prefix_from_prop_name(full_name: &str) -> String {
    // Strip first part of name from grenades and weapons.
    // if weapon prop: CAK47.m_iClip1 => m_iClip1
    // if grenade: CSmokeGrenadeProjectile.CBodyComponentBaseAnimGraph.m_cellX => CBodyComponentBaseAnimGraph.m_cellX
    if is_grenade_or_weapon(full_name) {
        strip_class_prefix(full_name).to_string()
    } else {
        full_name.to_string()
    }
}

pub fn is_grenade_or_weapon(full_name: &str) -> bool {
    let class = full_name.split('.').next().unwrap_or("");
    let is_weapon_prop = (class.contains("Weapon") || class.contains("AK")) && !class.contains("Player")
        || class.contains("Knife")
        || class.contains("CDEagle")
        || class.contains("C4")
        || class.contains("Molo")
        || class.contains("Inc")
        || class.contains("Infer");

    let is_projectile_prop =
        (class.contains("Projectile") || class.contains("Grenade") || class.contains("Flash")) && !class.contains("Player");
    is_weapon_prop || is_projectile_prop
}
