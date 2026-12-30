use crate::entity_handle::{entity_handle_index, INVALID_ENTITY_ID};
use crate::first_pass::prop_controller::PLAYER_ENTITY_HANDLE_MISSING;
use crate::first_pass::prop_controller::PropController;
use crate::first_pass::prop_controller::PropInfo;
use crate::first_pass::prop_controller::ITEM_PURCHASE_COST;
use crate::first_pass::prop_controller::ITEM_PURCHASE_DEF_IDX;
use crate::first_pass::prop_controller::SPECTATOR_TEAM_NUM;
use crate::first_pass::prop_controller::WEAPON_FLOAT;
use crate::first_pass::prop_controller::WEAPON_PAINT_SEED;
use crate::first_pass::read_bits::DemoParserError;
use crate::first_pass::sendtables::Field;
use crate::first_pass::sendtables::FieldInfo;
use crate::first_pass::stringtables::UserInfo;
use crate::maps::HIT_GROUP;
use crate::maps::ROUND_WIN_REASON;
use crate::maps::ROUND_WIN_REASON_TO_WINNER;
use crate::second_pass::collect_data::PropType;
use crate::second_pass::entities::Entity;
use crate::second_pass::entities::PlayerMetaData;
use crate::second_pass::parser_settings::SecondPassParser;
use crate::second_pass::parser_settings::SpecialIDs;
use crate::second_pass::variants::*;
use csgoproto::CMsgPlayerBulletHit;
use csgoproto::CMsgTeFireBullets;
use csgoproto::csvc_msg_game_event::KeyT;
use csgoproto::maps::WEAPINDICIES;
use csgoproto::CUserMessageSayText;
use csgoproto::CUserMessageSayText2;
use csgoproto::CcsUsrMsgServerRankUpdate;
use csgoproto::CnetMsgSetConVar;
use csgoproto::CsvcMsgGameEvent;
use itertools::Itertools;
use prost::Message;
use serde::ser::SerializeMap;
use serde::Serialize;
use crate::second_pass::entities::EntityType;
use crate::first_pass::prop_controller::FLATTENED_VEC_MAX_LEN;
use crate::first_pass::prop_controller::ITEM_PURCHASE_HANDLE;
use crate::first_pass::prop_controller::SELLBACK_COUNT;


static INTERNALEVENTFIELDS: &'static [&str] = &[
    "userid",
    "attacker",
    "assister",
    "userid_pawn",
    "attacker_pawn",
    "assister_pawn",
    "victim",
    "victim_pawn",
];
#[derive(Debug, Clone)]
pub struct RoundEnd {
    pub old_value: Option<Variant>,
    pub new_value: Option<Variant>,
}
#[derive(Debug, Clone)]
pub struct RoundWinReason {
    pub reason: i32,
}
/// Something was written in the list of what a player can sell back.
#[derive(Debug, Clone, PartialEq)]
pub struct SellbackList {
    pub entid: i32,
    /// From a fullpacket: the state, and nothing that happened.
    pub is_state: bool,
}
#[derive(Debug, Clone, PartialEq)]
pub struct MoneyChange {
    pub controller: i32,
    /// How much it went up. Below 0 when it went down.
    pub by: i32,
}
#[derive(Debug, Clone)]
pub enum GameEventInfo {
    RoundEnd(RoundEnd),
    RoundWinReason(RoundWinReason),
    FreezePeriodStart(bool),
    MatchEnd(),
    SellbackList(SellbackList),
    Balance(MoneyChange),
    CashSpent(MoneyChange),
    PlayerConnect(i32)
}

static ENTITIES_FIRST_EVENTS: &'static [&str] = &["inferno_startburn", "decoy_started", "inferno_expire"];
static REMOVEDEVENTS: &'static [&str] = &["server_cvar", "player_connect"];

const ENTITYIDNONE: i32 = INVALID_ENTITY_ID;
// https://developer.valvesoftware.com/wiki/SteamID
const STEAMID64INDIVIDUALIDENTIFIER: u64 = 0x0110000100000000;
const MAX_GAME_EVENT_FALLBACK_BYTES: usize = 1024 * 1024;

#[derive(Clone, PartialEq, prost::Message)]
struct GameEventRawStrings {
    #[prost(string, optional, tag = "1")]
    event_name: Option<String>,
    #[prost(int32, optional, tag = "2")]
    eventid: Option<i32>,
    #[prost(message, repeated, tag = "3")]
    keys: Vec<GameEventRawKey>,
}

#[derive(Clone, PartialEq, prost::Message)]
struct GameEventRawKey {
    #[prost(int32, optional, tag = "1")]
    r#type: Option<i32>,
    #[prost(bytes = "vec", optional, tag = "2")]
    val_string: Option<Vec<u8>>,
    #[prost(float, optional, tag = "3")]
    val_float: Option<f32>,
    #[prost(int32, optional, tag = "4")]
    val_long: Option<i32>,
    #[prost(int32, optional, tag = "5")]
    val_short: Option<i32>,
    #[prost(int32, optional, tag = "6")]
    val_byte: Option<i32>,
    #[prost(bool, optional, tag = "7")]
    val_bool: Option<bool>,
    #[prost(uint64, optional, tag = "8")]
    val_uint64: Option<u64>,
}

fn decode_game_event(bytes: &[u8]) -> Result<CsvcMsgGameEvent, DemoParserError> {
    match CsvcMsgGameEvent::decode(bytes) {
        Ok(event) => Ok(event),
        Err(_) => {
            if bytes.len() > MAX_GAME_EVENT_FALLBACK_BYTES {
                return Err(DemoParserError::MalformedMessage);
            }
            // Only val_string changes type here; other invalid fields still fail decoding.
            let raw = GameEventRawStrings::decode(bytes).map_err(|_| DemoParserError::MalformedMessage)?;
            Ok(CsvcMsgGameEvent {
                event_name: raw.event_name,
                eventid: raw.eventid,
                keys: raw.keys.into_iter().map(|key| KeyT {
                    r#type: key.r#type,
                    val_string: key.val_string.map(|value| String::from_utf8_lossy(&value).into_owned()),
                    val_float: key.val_float,
                    val_long: key.val_long,
                    val_short: key.val_short,
                    val_byte: key.val_byte,
                    val_bool: key.val_bool,
                    val_uint64: key.val_uint64,
                }).collect(),
            })
        }
    }
}

impl<'a> SecondPassParser<'a> {
    pub fn parse_event(&mut self, bytes: &[u8]) -> Result<Option<GameEvent>, DemoParserError> {
        if self.wanted_events.len() == 0 && self.wanted_events.first() != Some(&"all".to_string()) {
            return Ok(None);
        }

        let event = decode_game_event(bytes)?;
        // Check if this events id is found in our game event list
        let event_desc = match self.ge_list.get(&event.eventid()) {
            Some(desc) => desc,
            None => {
                return Ok(None);
            }
        };
        if let Some(event_name) = &event_desc.name {
            self.game_events_counter.insert(event_name.to_owned());
        }
        // Return early if this is not a wanted event.
        if !self.wanted_events.contains(&event_desc.name().to_string()) && self.wanted_events.first() != Some(&"all".to_string()) {
            return Ok(None);
        }
        if REMOVEDEVENTS.contains(&event_desc.name()) {
            return Ok(None);
        }
        let mut event_fields: Vec<EventField> = vec![];

        // Parsing game events is this easy, the complexity comes from adding "extra" fields into events.
        for i in 0..event.keys.len() {
            let ge = &event.keys[i];
            let Some(desc) = event_desc.keys.get(i) else {
                return Err(DemoParserError::MalformedMessage);
            };
            let val = parse_key(ge);
            event_fields.push(EventField {
                name: desc.name().to_owned(),
                data: val,
            });
        }
        if ENTITIES_FIRST_EVENTS.contains(&event_desc.name()) {
            let event = GameEvent {
                fields: event_fields,
                name: event_desc.name().to_string(),
                tick: self.tick,
            };
            return Ok(Some(event));
        } else {
            // Add extra fields
            event_fields.extend(self.find_extra(&event_fields)?);
            // Remove fields that user does nothing with like userid and user_pawn
            event_fields.retain(|ref x| !INTERNALEVENTFIELDS.contains(&x.name.as_str()));
            let mut event = GameEvent {
                fields: event_fields,
                name: event_desc.name().to_string(),
                tick: self.tick,
            };
            self.cleanups(&mut event);
            self.game_events.push(event);
        }
        Ok(None)
    }
    fn cleanups(&self, event: &mut GameEvent) {
        // Contains some fixed like renaming weapons to be consistent.
        for field in &mut event.fields {
            if field.name == "hitgroup" {
                if let Some(Variant::I32(i)) = field.data {
                    if let Some(str) = HIT_GROUP.get(&i) {
                        field.data = Some(Variant::String(str.to_string()))
                    } else {
                        field.data = Some(Variant::String(i.to_string()))
                    }
                }
            }
        }
    }
    pub fn resolve_wrong_order_event(&mut self, events: &mut Vec<GameEvent>) -> Result<(), DemoParserError> {
        for event in events {
            event.fields.extend(self.find_extra(&event.fields)?);
            // Remove fields that user does nothing with like userid and user_pawn
            event.fields.retain(|ref x| !INTERNALEVENTFIELDS.contains(&x.name.as_str()));
            let event = GameEvent {
                fields: event.fields.clone(),
                name: event.name.to_string(),
                tick: self.tick,
            };
            self.game_events.push(event);
        }
        Ok(())
    }

    pub fn find_user_by_userid(&self, userid: i32) -> Option<&UserInfo> {
        for player in self.stringtable_players.values() {
            if player.userid & 0xFF == userid {
                return Some(player);
            }
        }
        // Fallback for old demos?
        for player in self.stringtable_players.values() {
            if player.userid == userid {
                return Some(player);
            }
        }
        return None;
    }
    pub fn find_user_by_controller_id(&self, userid: i32) -> Option<&PlayerMetaData> {
        for (_, player) in &self.players {
            if player.controller_entid == Some(userid) {
                return Some(player);
            }
        }
        return None;
    }
    pub fn entity_id_from_userid(&self, userid: i32) -> Option<i32> {
        if let Some(userinfo) = self.find_user_by_userid(userid) {
            for player in self.players.values() {
                if player.steamid == Some(userinfo.steamid) {
                    if let Some(entity_id) = player.player_entity_id {
                        return Some(entity_id);
                    }
                }
            }
        }
        return None;
    }
    pub fn find_extra(&self, fields: &Vec<EventField>) -> Result<Vec<EventField>, DemoParserError> {
        let mut extra_fields = vec![];
        // Always add tick to event
        extra_fields.push(EventField {
            name: "tick".to_owned(),
            data: Some(Variant::I32(self.tick)),
        });

        for field in fields {
            // Fields that refer to players
            let prefix = match field.name.as_str() {
                "attacker" => "attacker",
                "userid" => "user",
                "assister" => "assister",
                "victim" => "victim",
                // edge case in some events
                "entityid" => {
                    let field_names: Vec<&String> = fields.iter().map(|x| &x.name).collect();
                    if field_names.contains(&&"userid".to_string()) {
                        continue;
                    } else {
                        "user"
                    }
                }
                // Another edge case
                // Only add iff "userid" is missing in the event...
                "userid_pawn" => {
                    let field_names: Vec<&String> = fields.iter().map(|x| &x.name).collect();
                    if !field_names.contains(&&"userid".to_string()) && !field_names.contains(&&"entityid".to_string()) {
                        "user"
                    } else {
                        continue;
                    }
                }
                _ => continue,
            };
            if let Some(Variant::I32(u)) = field.data {
                let entity_id = match field.name.as_str() {
                    "entityid" => self.grenade_owner_entid_from_grenade(&field.data),
                    "userid_pawn" => self.entity_id_from_user_pawn(u),
                    _ => self.entity_id_from_userid(u),
                };
                let entity_id = match entity_id {
                    Some(eid) => eid,
                    None => {
                        // player could not be found --> add None to output
                        extra_fields.extend(self.generate_empty_fields(prefix));
                        continue;
                    }
                };
                extra_fields.push(self.create_player_name_field(entity_id, prefix));
                extra_fields.push(self.create_player_steamid_field(entity_id, prefix));
                extra_fields.extend(self.find_extra_props_events(entity_id, prefix));
            }
        }
        // Values from Teams and Rules entity. Not bound to any player so can be added to any event.
        extra_fields.extend(self.find_non_player_props());
        Ok(extra_fields)
    }
    pub fn entity_id_from_user_pawn(&self, pawn_handle: i32) -> Option<i32> {
        Some(entity_handle_index(pawn_handle as u32))
    }
    pub fn grenade_owner_entid_from_grenade(&self, id_field: &Option<Variant>) -> Option<i32> {
        let prop_id = match self.prop_controller.special_ids.grenade_owner_id {
            Some(id) => id,
            None => return None,
        };
        if let Some(Variant::I32(id)) = id_field {
            if let Ok(Variant::U32(entity_id)) = self.get_prop_from_ent(&prop_id, &id) {
                return Some(entity_handle_index(entity_id));
            }
        }
        None
    }
    pub fn generate_empty_fields(&self, prefix: &str) -> Vec<EventField> {
        let mut extra_fields = vec![];
        // when pointer fails for some reason we need to add None to output
        for prop_info in &self.prop_controller.prop_infos {
            // These are meant for entities and should not be collected here
            if prop_info.prop_name == "tick" || prop_info.prop_name == "name" || prop_info.prop_name == "steamid" {
                continue;
            }
            if !prop_info.is_player_prop {
                continue;
            }
            extra_fields.push(EventField {
                name: prefix.to_owned() + "_" + &prop_info.prop_friendly_name,
                data: None,
            });
        }
        extra_fields.push(EventField {
            name: prefix.to_owned() + "_steamid",
            data: None,
        });
        extra_fields.push(EventField {
            name: prefix.to_owned() + "_name",
            data: None,
        });
        extra_fields
    }

    pub fn find_non_player_props(&self) -> Vec<EventField> {
        let mut extra_fields = vec![];
        for prop_info in &self.prop_controller.prop_infos {
            let fields = match prop_info.prop_type {
                PropType::Team => self.find_other_team_props(&prop_info),
                PropType::Rules => self.find_other_rules_props(&prop_info),
                PropType::GameTime => vec![EventField {
                    data: Some(Variant::F32(self.net_tick as f32 / 64.0)),
                    name: "game_time".to_string(),
                }],
                _ => vec![],
            };
            extra_fields.extend(fields);
        }
        extra_fields
    }

    pub fn find_other_rules_props(&self, prop_info: &PropInfo) -> Vec<EventField> {
        let mut extra_fields = vec![];
        let prop = match self.rules_entity_id {
            Some(entid) => match self.get_prop_from_ent(&prop_info.id, &entid) {
                Ok(p) => Some(p),
                Err(_e) => None,
            },
            None => None,
        };
        extra_fields.push(EventField {
            name: prop_info.prop_friendly_name.to_owned(),
            data: prop,
        });
        extra_fields
    }
    pub fn find_other_team_props(&self, prop_info: &PropInfo) -> Vec<EventField> {
        let mut extra_fields = vec![];
        let t = self.teams.team2_entid;
        let ct = self.teams.team3_entid;
        let t_prop = match t {
            Some(entid) => match self.get_prop_from_ent(&prop_info.id, &entid) {
                Ok(p) => Some(p),
                Err(_) => None,
            },
            None => None,
        };
        let ct_prop = match ct {
            Some(entid) => match self.get_prop_from_ent(&prop_info.id, &entid) {
                Ok(p) => Some(p),
                Err(_) => None,
            },
            None => None,
        };
        extra_fields.push(EventField {
            name: "t_".to_owned() + &prop_info.prop_friendly_name,
            data: t_prop,
        });
        extra_fields.push(EventField {
            name: "ct_".to_owned() + &prop_info.prop_friendly_name,
            data: ct_prop,
        });
        extra_fields
    }

    pub fn find_extra_props_events(&self, entity_id: i32, prefix: &str) -> Vec<EventField> {
        let mut extra_pairs = vec![];
        for prop_info in &self.prop_controller.prop_infos {
            // These props are collected in find_non_player_props()
            if !prop_info.is_player_prop {
                continue;
            }
            // These are meant for entities and should not be collected here
            if prop_info.prop_name == "tick" || prop_info.prop_name == "name" || prop_info.prop_name == "steamid" {
                continue;
            }
            if entity_id == ENTITYIDNONE {
                extra_pairs.push(EventField {
                    name: prefix.to_owned() + "_" + &prop_info.prop_friendly_name,
                    data: None,
                });
                continue;
            }
            let prop = match self.players.get(&entity_id) {
                Some(player_md) => match self.find_prop(&prop_info, &entity_id, player_md) {
                    Ok(p) => Some(p),
                    Err(_e) => None,
                },
                None => None,
            };
            match prop {
                Some(kd) => {
                    extra_pairs.push(EventField {
                        name: prefix.to_owned() + "_" + &prop_info.prop_friendly_name,
                        data: Some(kd),
                    });
                }
                None => {
                    extra_pairs.push(EventField {
                        name: prefix.to_owned() + "_" + &prop_info.prop_friendly_name,
                        data: None,
                    });
                }
            }
        }
        extra_pairs
    }
    pub fn create_player_name_field(&self, entity_id: i32, prefix: &str) -> EventField {
        if entity_id == ENTITYIDNONE {
            return EventField {
                name: prefix.to_owned() + "_name",
                data: None,
            };
        }
        let data = match self.players.get(&entity_id) {
            Some(player_md) => match &player_md.name {
                Some(name) => Some(Variant::String(name.clone())),
                None => None,
            },
            None => None,
        };
        EventField {
            name: prefix.to_owned() + "_name",
            data: data,
        }
    }
    pub fn create_player_steamid_field(&self, entity_id: i32, prefix: &str) -> EventField {
        if entity_id == ENTITYIDNONE {
            return EventField {
                name: prefix.to_owned() + "_steamid",
                data: None,
            };
        }
        let data = match self.players.get(&entity_id) {
            Some(player_md) => match player_md.steamid {
                Some(steamid) => Some(Variant::String(steamid.to_string())),
                None => None,
            },
            None => None,
        };
        EventField {
            name: prefix.to_owned() + "_steamid",
            data,
        }
    }
    pub fn player_from_steamid32(&self, steamid32: i32) -> Option<i32> {
        for (_entid, player) in &self.players {
            if let Some(steamid) = player.steamid {
                if steamid - STEAMID64INDIVIDUALIDENTIFIER == steamid32 as u64 {
                    if let Some(entity_id) = player.player_entity_id {
                        return Some(entity_id);
                    }
                }
            }
        }
        None
    }

    pub fn create_custom_event_parse_convars(&mut self, bytes: &[u8]) -> Result<(), DemoParserError> {
        self.game_events_counter.insert("server_cvar".to_string());
        if !self.wanted_events.contains(&"server_cvar".to_string()) && self.wanted_events.first() != Some(&"all".to_string()) {
            return Ok(());
        }
        let convar = match CnetMsgSetConVar::decode(bytes) {
            Ok(m) => m,
            Err(_e) => return Err(DemoParserError::MalformedMessage),
        };
        if let Some(convars) = &convar.convars {
            let mut fields = vec![];
            for var in &convars.cvars {
                fields.push(EventField {
                    data: Some(Variant::String(var.value().to_owned())),
                    name: "value".to_string(),
                });
                fields.push(EventField {
                    data: Some(Variant::String(var.name().to_string())),
                    name: "name".to_string(),
                });
                fields.push(EventField {
                    data: Some(Variant::I32(self.tick)),
                    name: "tick".to_string(),
                });
                fields.extend(self.find_non_player_props());
                let ge = GameEvent {
                    name: "server_cvar".to_string(),
                    fields: fields.clone(),
                    tick: self.tick,
                };
                self.game_events.push(ge);
                self.game_events_counter.insert("server_cvar".to_string());
            }
        }
        Ok(())
    }
    fn contains_round_end_event(events: &[GameEventInfo]) -> bool {
        events.iter().any(|s| match s {
            &GameEventInfo::RoundEnd(_) => true,
            _ => false,
        })
    }
    fn contains_freeze_period_start(events: &[GameEventInfo]) -> bool {
        events.iter().any(|s| match s {
            &GameEventInfo::FreezePeriodStart(_) => true,
            _ => false,
        })
    }
    fn contains_match_end(events: &[GameEventInfo]) -> bool {
        events.iter().any(|s| match s {
            &GameEventInfo::MatchEnd() => true,
            _ => false,
        })
    }
    pub fn emit_events(&mut self, events: Vec<GameEventInfo>) -> Result<(), DemoParserError> {
        self.handle_player_connect(&events)?;
        if SecondPassParser::contains_round_end_event(&events) {
            self.create_custom_event_round_end(&events)?;
        }
        if SecondPassParser::contains_freeze_period_start(&events) {
            self.create_custom_event_round_officially_ended(&events)?;
            self.create_custom_event_round_start(&events)?;
        }
        if SecondPassParser::contains_match_end(&events) {
            self.create_custom_event_match_end(&events)?;
        }
        self.create_custom_events_from_sellback_lists(&events);
        Ok(())
    }
    fn handle_player_connect(&mut self, events: &[GameEventInfo]) -> Result<(), DemoParserError>{
        for event in events{
            if let GameEventInfo::PlayerConnect(id) = event{
                // PlayerConnect already carries an entity index, not a handle.
                let entity_id = id;
                let team_num = match self.prop_controller.special_ids.teamnum {
                    Some(team_num_id) => match self.get_prop_from_ent(&team_num_id, entity_id) {
                        Ok(team_num) => match team_num {
                            Variant::U32(team_num) => Some(team_num),
                            _ => return Err(DemoParserError::IncorrectMetaDataProp),
                        },
                        Err(_) => None,
                    },
                    _ => None,
                };

                let name = match self.prop_controller.special_ids.player_name {
                    Some(id) => match self.get_prop_from_ent(&id, entity_id) {
                        Ok(team_num) => match team_num {
                            Variant::String(team_num) => Some(team_num),
                            _ => return Err(DemoParserError::IncorrectMetaDataProp),
                        },
                        Err(_) => None,
                    },
                    _ => None,
                };
                let steamid = match self.prop_controller.special_ids.steamid {
                    Some(id) => match self.get_prop_from_ent(&id, entity_id) {
                        Ok(team_num) => match team_num {
                            Variant::U64(team_num) => Some(team_num),
                            _ => return Err(DemoParserError::IncorrectMetaDataProp),
                        },
                        Err(_) => None,
                    },
                    _ => None,
                };
                let player_entid = match self.prop_controller.special_ids.player_pawn {
                    Some(id) => match self.get_prop_from_ent(&id, entity_id) {
                        Ok(player_entid) => match player_entid {
                            Variant::U32(handle) => Some(entity_handle_index(handle)),
                            _ => return Err(DemoParserError::IncorrectMetaDataProp),
                        },
                        Err(_) => None,
                    },
                    _ => None,
                };
                if let Some(e) = player_entid {
                    if e != PLAYER_ENTITY_HANDLE_MISSING && steamid != Some(0) && team_num != Some(SPECTATOR_TEAM_NUM) {
                        match self.should_remove(steamid) {
                            Some(eid) => {
                                self.players.remove(&eid);
                            }
                            None => {}
                        }
                        let p = PlayerMetaData {
                            name,
                            team_num,
                            player_entity_id: player_entid,
                            steamid,
                            controller_entid: Some(*entity_id),
                        };
                        if self.players.iter().all(|x| x.1.steamid != steamid){
                            self.create_custom_event_player_connect(&p)?;
                        }
                        self.players.insert(e,p.clone());
                    }
                }
            }
        }
        Ok(())
    }


    /// Makes `item_purchase`, and the `item_sold` that later sets its `was_sold`.
    ///
    /// The list gets longer only when something is bought. It gets shorter when an item is used,
    /// dropped or sold back. The entries behind that one then move up and are written again, so a
    /// write alone says nothing: what counts is how the whole list differs from before the packet.
    fn create_custom_events_from_sellback_lists(&mut self, events: &[GameEventInfo]) {
        let mut done: Vec<i32> = vec![];
        for event in events {
            let GameEventInfo::SellbackList(list) = event else { continue };
            if done.contains(&list.entid) {
                continue;
            }
            done.push(list.entid);
            let now = self.sellback_list(list.entid);
            let before = self.sellback_lists.insert(list.entid, now.clone()).unwrap_or_default();
            if list.is_state {
                continue;
            }
            let (gone, new_from) = compare_sellback_lists(&before, &now);
            let controller = self.players.get(&list.entid).and_then(|player| player.controller_entid);
            let change = |wanted: fn(&GameEventInfo) -> Option<&MoneyChange>| -> i32 {
                let changes = events.iter().filter_map(wanted).filter(|change| Some(change.controller) == controller);
                changes.map(|change| change.by).sum()
            };
            let balance = change(|event| match event {
                GameEventInfo::Balance(change) => Some(change),
                _ => None,
            });
            let spent = change(|event| match event {
                GameEventInfo::CashSpent(change) => Some(change),
                _ => None,
            });
            for entry in sold_back(&gone, balance, spent) {
                self.create_custom_event_weapon_sold(list.entid, &entry);
            }
            for (slot, entry) in now.iter().enumerate().skip(new_from) {
                self.create_custom_event_weapon_purchase(list.entid, slot as u32, entry);
            }
        }
    }
    fn sellback_list(&self, entid: i32) -> Vec<SellbackEntry> {
        let count = match self.get_prop_from_ent(&SELLBACK_COUNT, &entid) {
            Ok(Variant::U32(count)) => count.min(MAX_SELLBACK_ENTRIES),
            _ => 0,
        };
        let entry = |slot: u32| {
            let Ok(Variant::U32(def_idx)) = self.get_prop_from_ent(&(ITEM_PURCHASE_DEF_IDX + slot), &entid) else {
                return None;
            };
            let Ok(Variant::I32(cost)) = self.get_prop_from_ent(&(ITEM_PURCHASE_COST + slot), &entid) else {
                return None;
            };
            let handle = match self.get_prop_from_ent(&(ITEM_PURCHASE_HANDLE + slot), &entid) {
                Ok(Variant::U64(handle)) => Some(handle),
                _ => None,
            };
            Some(SellbackEntry { def_idx, cost, handle })
        };
        (0..count).map_while(entry).collect()
    }
    fn create_custom_event_weapon_sold(&mut self, entid: i32, entry: &SellbackEntry) {
        // This event is always emitted and is always removed in the end.
        let Ok(player) = self.find_player_metadata(entid) else { return };
        let mut fields = vec![];
        fields.push(EventField {
            data: self.create_name(player).ok(),
            name: "name".to_string(),
        });
        fields.push(EventField {
            data: Some(Variant::U64(player.steamid.unwrap_or(0))),
            name: "steamid".to_string(),
        });
        fields.push(EventField {
            data: Some(Variant::I32(self.tick)),
            name: "tick".to_string(),
        });
        fields.push(EventField {
            data: WEAPINDICIES.get(&entry.def_idx).map(|name| Variant::String(name.to_string())),
            name: "weapon_name".to_string(),
        });
        fields.push(EventField {
            data: Some(Variant::U32(entry.def_idx)),
            name: "defindex".to_string(),
        });
        fields.push(EventField {
            data: Some(Variant::I32(entry.cost)),
            name: "cost".to_string(),
        });
        fields.extend(self.find_extra_props_events(entid, "user"));
        fields.extend(self.find_non_player_props());
        let ge = GameEvent {
            name: "item_sold".to_string(),
            fields,
            tick: self.tick,
        };
        self.game_events.push(ge);
        self.game_events_counter.insert("item_sold".to_string());
    }
    fn create_custom_event_weapon_purchase(&mut self, entid: i32, inventory_slot: u32, entry: &SellbackEntry) {
        self.game_events_counter.insert("item_purchase".to_string());
        if !self.wanted_events.contains(&"item_purchase".to_string()) && self.wanted_events.first() != Some(&"all".to_string()) {
            return;
        }
        let Ok(player) = self.find_player_metadata(entid) else { return };
        let weapon_entid = entry.handle.map_or(ENTITYIDNONE, |handle| entity_handle_index(handle as u32));
        let mut fields = vec![];
        fields.push(EventField {
            data: WEAPINDICIES.get(&entry.def_idx).map(|name| Variant::String(name.to_string())),
            name: "item_name".to_string(),
        });
        fields.push(EventField {
            data: Some(Variant::U32(entry.def_idx)),
            name: "defindex".to_string(),
        });
        fields.push(EventField {
            data: self.create_name(player).ok(),
            name: "name".to_string(),
        });
        fields.push(EventField {
            data: Some(Variant::U64(player.steamid.unwrap_or(0))),
            name: "steamid".to_string(),
        });
        fields.push(EventField {
            data: Some(Variant::U32(inventory_slot)),
            name: "inventory_slot".to_string(),
        });
        fields.push(EventField {
            data: Some(Variant::I32(entry.cost)),
            name: "cost".to_string(),
        });
        fields.push(EventField {
            data: Some(Variant::I32(self.tick)),
            name: "tick".to_string(),
        });
        fields.push(EventField {
            data: self.get_prop_from_ent(&WEAPON_FLOAT, &weapon_entid).ok(),
            name: "float".to_string(),
        });
        fields.push(EventField {
            data: self.find_weapon_skin(&weapon_entid).ok(),
            name: "skin".to_string(),
        });
        fields.push(EventField {
            data: self.find_weapon_skin_id(&weapon_entid).ok(),
            name: "skin_id".to_string(),
        });
        fields.push(EventField {
            data: self.get_prop_from_ent(&WEAPON_PAINT_SEED, &weapon_entid).ok(),
            name: "paint_seed".to_string(),
        });
        fields.push(EventField {
            data: self.find_stickers(&weapon_entid).ok(),
            name: "stickers".to_string(),
        });
        let custom_name = if let Some(custom_name_id) = self.prop_controller.special_ids.custom_name {
            self.get_prop_from_ent(&custom_name_id, &weapon_entid).ok()
        } else {
            None
        };
        fields.push(EventField {
            data: custom_name,
            name: "custom_name".to_string(),
        });
        fields.extend(self.find_extra_props_events(entid, "user"));
        fields.extend(self.find_non_player_props());
        let ge = GameEvent {
            name: "item_purchase".to_string(),
            fields,
            tick: self.tick,
        };
        self.game_events.push(ge);
    }
    fn extract_win_reason(&self, events: &[GameEventInfo]) -> Option<Variant> {
        for event in events {
            if let GameEventInfo::RoundWinReason(reason) = event {
                match ROUND_WIN_REASON.get(&reason.reason) {
                    Some(name) => {
                        return Some(Variant::String(name.to_string()));
                    }
                    _ => return Some(Variant::String(reason.reason.to_string())),
                }
            }
        }
        None
    }
    fn extract_winner(&self, events: &[GameEventInfo]) -> Option<Variant> {
        for event in events {
            if let GameEventInfo::RoundWinReason(reason) = event {
                match ROUND_WIN_REASON_TO_WINNER.get(&reason.reason) {
                    Some(name) => {
                        return Some(Variant::String(name.to_string()));
                    }
                    _ => return Some(Variant::String(reason.reason.to_string())),
                }
            }
        }
        None
    }
    fn extract_round_end(&self, events: &[GameEventInfo]) -> Option<RoundEnd> {
        for event in events {
            if let GameEventInfo::RoundEnd(round_end) = event {
                return Some(round_end.clone());
            }
        }
        None
    }
    pub fn create_custom_event_round_end(&mut self, events: &[GameEventInfo]) -> Result<(), DemoParserError> {
        self.game_events_counter.insert("round_end".to_string());
        if !self.wanted_events.contains(&"round_end".to_string()) && self.wanted_events.first() != Some(&"all".to_string()) {
            return Ok(());
        }
        let event = match self.extract_round_end(&events) {
            Some(event) => event,
            None => return Ok(()),
        };
        if let (Some(Variant::U32(old)), Some(Variant::U32(new))) = (&event.old_value, &event.new_value) {
            if new - old != 1 {
                return Ok(());
            }
            let mut fields = vec![];
            fields.extend(self.find_non_player_props());
            fields.push(EventField {
                data: Some(Variant::U32(*old)),
                name: "round".to_string(),
            });
            fields.push(EventField {
                data: SecondPassParser::extract_win_reason(&self, &events),
                name: "reason".to_string(),
            });
            fields.push(EventField {
                data: SecondPassParser::extract_winner(&self, &events),
                name: "winner".to_string(),
            });
            fields.push(EventField {
                data: Some(Variant::I32(self.tick)),
                name: "tick".to_string(),
            });
            let ge = GameEvent {
                name: "round_end".to_string(),
                fields,
                tick: self.tick,
            };
            self.game_events.push(ge);
            self.game_events_counter.insert("rank_update".to_string());
        }

        Ok(())
    }

    pub fn create_custom_event_round_officially_ended(&mut self, _events: &[GameEventInfo]) -> Result<(), DemoParserError> {
        self.game_events_counter.insert("round_officially_ended".to_string());
        if !self.wanted_events.contains(&"round_officially_ended".to_string()) && self.wanted_events.first() != Some(&"all".to_string()) {
            return Ok(());
        }

        // if round is 1 then we shouldn't publish `round_officially_ended`
        // as there is no prior round
        // keep an eye on this for potential bugs, possibly during match medic
        if let Some(Variant::I32(x)) = self.find_current_round() {
            if x <= 1 {
                return Ok(());
            }
        }

        let mut fields = vec![];
        fields.extend(self.find_non_player_props());

        fields.push(EventField {
            data: Some(Variant::I32(self.tick)),
            name: "tick".to_string(),
        });
        let ge = GameEvent {
            name: "round_officially_ended".to_string(),
            fields,
            tick: self.tick,
        };
        self.game_events.push(ge);

        Ok(())
    }

    pub fn create_custom_event_match_end(&mut self, _events: &[GameEventInfo]) -> Result<(), DemoParserError> {
        self.game_events_counter.insert("cs_win_panel_match".to_string());
        if !self.wanted_events.contains(&"cs_win_panel_match".to_string()) && self.wanted_events.first() != Some(&"all".to_string()) {
            return Ok(());
        }

        let mut fields = vec![];
        fields.extend(self.find_non_player_props());
        fields.push(EventField {
            data: Some(Variant::I32(self.tick)),
            name: "tick".to_string(),
        });
        let ge = GameEvent {
            name: "cs_win_panel_match".to_string(),
            fields,
            tick: self.tick,
        };
        self.game_events.push(ge);

        Ok(())
    }

    pub fn find_current_round(&self) -> Option<Variant> {
        if let Some(prop_id) = self.prop_controller.special_ids.total_rounds_played {
            match self.rules_entity_id {
                Some(entid) => match self.get_prop_from_ent(&prop_id, &entid).ok() {
                    Some(Variant::I32(val)) => return Some(Variant::I32(val + 1)),
                    _ => {}
                },
                None => return None,
            }
        }
        None
    }
    pub fn create_custom_event_chat_message(&mut self, msg_bytes: &[u8]) -> Result<(), DemoParserError> {
        self.game_events_counter.insert("chat_message".to_string());
        if !self.wanted_events.contains(&"chat_message".to_string()) && self.wanted_events.first() != Some(&"all".to_string()) {
            return Ok(());
        }
        let chat_msg = match CUserMessageSayText2::decode(msg_bytes) {
            Ok(msg) => msg,
            Err(_) => return Err(DemoParserError::MalformedMessage),
        };
        let mut fields = vec![];
        let controller_id = chat_msg.entityindex();
        let res = self.find_user_by_controller_id(controller_id);
        let entity_id = match res {
            Some(metadata) => metadata.player_entity_id.unwrap_or(i32::MAX),
            _ => i32::MAX,
        };
        fields.push(self.create_player_name_field(entity_id, "user"));
        fields.push(self.create_player_steamid_field(entity_id, "user"));
        fields.extend(self.find_extra_props_events(entity_id, "user"));
        fields.push(EventField {
            data: Some(Variant::String(chat_msg.param2().to_owned())),
            name: "chat_message".to_string(),
        });
        fields.push(EventField {
            data: Some(Variant::I32(self.tick)),
            name: "tick".to_string(),
        });
        fields.extend(self.find_non_player_props());
        let ge = GameEvent {
            name: "chat_message".to_string(),
            fields,
            tick: self.tick,
        };
        self.game_events.push(ge);
        Ok(())
    }
    pub fn create_custom_event_server_message(&mut self, msg_bytes: &[u8]) -> Result<(), DemoParserError> {
        self.game_events_counter.insert("server_message".to_string());
        if !self.wanted_events.contains(&"server_message".to_string()) && self.wanted_events.first() != Some(&"all".to_string()) {
            return Ok(());
        }
        let chat_msg = match CUserMessageSayText::decode(msg_bytes) {
            Ok(msg) => msg,
            Err(_) => return Err(DemoParserError::MalformedMessage),
        };
        let mut fields = vec![];
        fields.push(EventField {
            data: Some(Variant::String(chat_msg.text().to_owned())),
            name: "server_message".to_string(),
        });
        fields.push(EventField {
            data: Some(Variant::I32(self.tick)),
            name: "tick".to_string(),
        });
        fields.extend(self.find_non_player_props());
        let ge = GameEvent {
            name: "server_message".to_string(),
            fields,
            tick: self.tick,
        };
        self.game_events.push(ge);
        Ok(())
    }

    pub fn create_custom_event_round_start(&mut self, _events: &[GameEventInfo]) -> Result<(), DemoParserError> {
        self.game_events_counter.insert("round_start".to_string());
        if !self.wanted_events.contains(&"round_start".to_string()) && self.wanted_events.first() != Some(&"all".to_string()) {
            return Ok(());
        }
        let mut fields = vec![];
        fields.push(EventField {
            data: self.find_current_round(),
            name: "round".to_string(),
        });
        fields.push(EventField {
            data: Some(Variant::I32(self.tick)),
            name: "tick".to_string(),
        });
        fields.extend(self.find_non_player_props());
        let ge = GameEvent {
            name: "round_start".to_string(),
            fields,
            tick: self.tick,
        };
        self.game_events.push(ge);
        Ok(())
    }

    pub fn create_custom_event_player_bullet_hit(
        &mut self,
        msg_bytes: &[u8],
    ) -> Result<(), DemoParserError> {

        self.game_events_counter
            .insert("player_bullet_hit".to_string());

        if !self.wanted_events.contains(&"player_bullet_hit".to_string())
            && self.wanted_events.first() != Some(&"all".to_string())
        {
            return Ok(());
        }

        let msg = match CMsgPlayerBulletHit::decode(msg_bytes) {
            Ok(msg) => msg,
            Err(_) => return Err(DemoParserError::MalformedMessage),
        };

        let mut fields = vec![];

        fields.push(EventField {
            name: "tick".to_string(),
            data: Some(Variant::I32(self.tick)),
        });

        fields.push(EventField {
            name: "round".to_string(),
            data: self.find_current_round(),
        });

        fields.push(EventField {
            name: "attacker_slot".to_string(),
            data: msg.attacker_slot.map(Variant::I32),
        });

        fields.push(EventField {
            name: "victim_slot".to_string(),
            data: msg.victim_slot.map(Variant::I32),
        });

        fields.push(EventField {
            name: "victim_pos_x".to_string(),
            data: msg.victim_pos.as_ref().and_then(|v| v.x).map(Variant::F32),
        });

        fields.push(EventField {
            name: "victim_pos_y".to_string(),
            data: msg.victim_pos.as_ref().and_then(|v| v.y).map(Variant::F32),
        });

        fields.push(EventField {
            name: "victim_pos_z".to_string(),
            data: msg.victim_pos.as_ref().and_then(|v| v.z).map(Variant::F32),
        });

        fields.push(EventField {
            name: "hit_group".to_string(),
            data: msg.hit_group.map(Variant::I32),
        });

        fields.push(EventField {
            name: "damage".to_string(),
            data: msg.damage.map(Variant::I32),
        });

        fields.push(EventField {
            name: "penetration_count".to_string(),
            data: msg.penetration_count.map(Variant::I32),
        });

        fields.push(EventField {
            name: "is_kill".to_string(),
            data: msg.is_kill.map(Variant::Bool),
        });

        let ge = GameEvent {
            name: "player_bullet_hit".to_string(),
            fields,
            tick: self.tick,
        };

        self.game_events.push(ge);

        Ok(())
    }
    pub fn create_custom_event_player_connect(
        &mut self,
        player_metadata: &PlayerMetaData,
    ) -> Result<(), DemoParserError> {
        self.game_events_counter.insert("player_first_connect".to_string());
        if !self.wanted_events.contains(&"player_first_connect".to_string()) && self.wanted_events.first() != Some(&"all".to_string()) {
            return Ok(());
        }
        let mut fields = vec![];
        fields.push(EventField {
            data: Some(Variant::I32(player_metadata.player_entity_id.unwrap_or(0))),
            name: "player_entity_id".to_string(),
        });
        fields.push(EventField {
            data: Some(Variant::U64(player_metadata.steamid.unwrap_or(0))),
            name: "steamid".to_string(),
        });
        fields.push(EventField {
            data: Some(Variant::String(player_metadata.clone().name.unwrap_or("".to_string()))),
            name: "name".to_string(),
        });
        let team=  match player_metadata.team_num {
            Some(1) => "spectator",
            Some(2) => "T",
            Some(3) => "CT",
            _ => "unknown team",
        };
        fields.push(EventField {
            data: Some(Variant::String(team.to_string())),
            name: "team".to_string(),
        });
        fields.push(EventField {
            data: Some(Variant::I32(self.tick)),
            name: "tick".to_string(),
        });
        fields.extend(self.find_non_player_props());
        let entity_id = player_metadata.player_entity_id.unwrap_or(0);
        fields.extend(self.find_extra_props_events(entity_id, "user"));

        let ge = GameEvent {
            name: "player_first_connect".to_string(),
            fields,
            tick: self.tick,
        };
        self.game_events.push(ge);
    
        Ok(())
    }

    pub fn create_custom_event_fire_bullets(
        &mut self,
        msg_bytes: &[u8],
    ) -> Result<(), DemoParserError> {

        self.game_events_counter
            .insert("fire_bullets".to_string());

        if !self.wanted_events.contains(&"fire_bullets".to_string())
            && self.wanted_events.first() != Some(&"all".to_string())
        {
            return Ok(());
        }

        let msg = match CMsgTeFireBullets::decode(msg_bytes) {
            Ok(msg) => msg,
            Err(_) => return Err(DemoParserError::MalformedMessage),
        };

        let mut fields = vec![];

        fields.push(EventField {
            name: "tick".to_string(),
            data: Some(Variant::I32(self.tick)),
        });

        fields.push(EventField {
            name: "round".to_string(),
            data: self.find_current_round(),
        });

        fields.push(EventField {
            name: "origin_x".to_string(),
            data: msg.origin.as_ref().and_then(|v| v.x).map(Variant::F32),
        });

        fields.push(EventField {
            name: "origin_y".to_string(),
            data: msg.origin.as_ref().and_then(|v| v.y).map(Variant::F32),
        });

        fields.push(EventField {
            name: "origin_z".to_string(),
            data: msg.origin.as_ref().and_then(|v| v.z).map(Variant::F32),
        });

        fields.push(EventField {
            name: "angles_x".to_string(),
            data: msg.angles.as_ref().and_then(|a| a.x).map(Variant::F32),
        });

        fields.push(EventField {
            name: "angles_y".to_string(),
            data: msg.angles.as_ref().and_then(|a| a.y).map(Variant::F32),
        });

        fields.push(EventField {
            name: "angles_z".to_string(),
            data: msg.angles.as_ref().and_then(|a| a.z).map(Variant::F32),
        });

        fields.push(EventField {
            name: "ent_origin_x".to_string(),
            data: msg.ent_origin.as_ref().and_then(|v| v.x).map(Variant::F32),
        });

        fields.push(EventField {
            name: "ent_origin_y".to_string(),
            data: msg.ent_origin.as_ref().and_then(|v| v.y).map(Variant::F32),
        });

        fields.push(EventField {
            name: "ent_origin_z".to_string(),
            data: msg.ent_origin.as_ref().and_then(|v| v.z).map(Variant::F32),
        });

        fields.push(EventField {
            name: "weapon_id".to_string(),
            data: msg.weapon_id.map(Variant::U32),
        });

        fields.push(EventField {
            name: "item_def_index".to_string(),
            data: msg.item_def_index.map(|v| Variant::U32(v as u32)),
        });

        fields.push(EventField {
            name: "player".to_string(),
            data: msg.player.map(Variant::U32),
        });

        fields.push(EventField {
            name: "mode".to_string(),
            data: msg.mode.map(Variant::U32),
        });

        fields.push(EventField {
            name: "attack_type".to_string(),
            data: msg.attack_type.map(Variant::U32),
        });

        fields.push(EventField {
            name: "seed".to_string(),
            data: msg.seed.map(Variant::U32),
        });

        fields.push(EventField {
            name: "inaccuracy".to_string(),
            data: msg.inaccuracy.map(Variant::F32),
        });

        fields.push(EventField {
            name: "recoil_index".to_string(),
            data: msg.recoil_index.map(Variant::F32),
        });

        fields.push(EventField {
            name: "spread".to_string(),
            data: msg.spread.map(Variant::F32),
        });

        fields.push(EventField {
            name: "num_bullets_remaining".to_string(),
            data: msg.num_bullets_remaining.map(Variant::U32),
        });

        fields.push(EventField {
            name: "sound_type".to_string(),
            data: msg.sound_type.map(Variant::I32),
        });

        fields.push(EventField {
            name: "sound_dsp_effect".to_string(),
            data: msg.sound_dsp_effect.map(Variant::U32),
        });

        fields.push(EventField {
            name: "player_inair".to_string(),
            data: msg.player_inair.map(Variant::Bool),
        });
        fields.push(EventField {
            name: "player_scoped".to_string(),
            data: msg.player_scoped.map(Variant::Bool),
        });
        let entity_id = entity_handle_index(msg.player.unwrap_or(0));
        fields.push(self.create_player_name_field(entity_id, "user"));
        fields.push(self.create_player_steamid_field(entity_id, "user"));
        fields.extend(self.find_extra_props_events(entity_id, "user"));

        let ge = GameEvent {
            name: "fire_bullets".to_string(),
            fields,
            tick: self.tick,
        };
        self.game_events.push(ge);
        Ok(())
    }


    pub fn create_custom_event_rank_update(&mut self, msg_bytes: &[u8]) -> Result<(), DemoParserError> {
        self.game_events_counter.insert("rank_update".to_string());
        if !self.wanted_events.contains(&"rank_update".to_string()) && self.wanted_events.first() != Some(&"all".to_string()) {
            return Ok(());
        }
        let update_msg = match CcsUsrMsgServerRankUpdate::decode(msg_bytes) {
            Ok(m) => m,
            Err(_e) => return Err(DemoParserError::MalformedMessage),
        };

        for update in update_msg.rank_update {
            let mut fields = vec![];

            let entity_id = match self.player_from_steamid32(update.account_id.unwrap_or(-1)) {
                Some(eid) => eid,
                None => continue,
            };

            fields.push(self.create_player_name_field(entity_id, "user"));
            fields.push(self.create_player_steamid_field(entity_id, "user"));
            fields.extend(self.find_extra_props_events(entity_id, "user"));

            fields.push(EventField {
                data: Some(Variant::I32(update.num_wins())),
                name: "num_wins".to_string(),
            });
            fields.push(EventField {
                data: Some(Variant::I32(update.rank_old())),
                name: "rank_old".to_string(),
            });
            fields.push(EventField {
                data: Some(Variant::I32(update.rank_new())),
                name: "rank_new".to_string(),
            });
            fields.push(EventField {
                data: Some(Variant::F32(update.rank_change())),
                name: "rank_change".to_string(),
            });
            fields.push(EventField {
                data: Some(Variant::I32(update.rank_type_id())),
                name: "rank_type_id".to_string(),
            });
            fields.push(EventField {
                data: Some(Variant::I32(self.tick)),
                name: "tick".to_string(),
            });
            fields.extend(self.find_non_player_props());
            let ge = GameEvent {
                name: "rank_update".to_string(),
                fields,
                tick: self.tick,
            };
            self.game_events.push(ge);
        }
        Ok(())
    }
    pub fn listen_for_events(
        entity: &mut Entity,
        result: &Variant,
        _field: &Field,
        field_info: Option<FieldInfo>,
        prop_controller: &PropController,
        special_ids: &SpecialIDs,
        is_fullpacket:bool,
        events: &mut Vec<GameEventInfo>,
    ) {
        // Might want to start splitting this function
        if let Some(fi) = field_info {
            if entity.entity_type == EntityType::PlayerController{
                if let Some(f) = field_info{
                    let connect_ids = [special_ids.teamnum,  special_ids.player_name, special_ids.steamid, special_ids.player_pawn];
                    if connect_ids.contains(&Some(f.prop_id)) {
                        events.push(GameEventInfo::PlayerConnect(entity.entity_id));
                    }
                }
            }
            let in_sellback_list = |base: u32| (base..base + FLATTENED_VEC_MAX_LEN).contains(&fi.prop_id);
            if fi.prop_id == SELLBACK_COUNT || [ITEM_PURCHASE_DEF_IDX, ITEM_PURCHASE_COST, ITEM_PURCHASE_HANDLE].into_iter().any(in_sellback_list) {
                events.push(GameEventInfo::SellbackList(SellbackList {
                    entid: entity.entity_id,
                    is_state: is_fullpacket,
                }));
            }
            if is_fullpacket{
                return;
            }

            // round end
            if let Some(id) = prop_controller.special_ids.round_end_count {
                if fi.prop_id == id {
                    events.push(GameEventInfo::RoundEnd(RoundEnd {
                        old_value: entity.props.get(&id).cloned(),
                        new_value: Some(result.clone()),
                    }));
                }
            }
            // Round win reason
            if let Some(id) = prop_controller.special_ids.round_win_reason {
                if fi.prop_id == id {
                    if let Variant::I32(reason) = result {
                        events.push(GameEventInfo::RoundWinReason(RoundWinReason { reason: *reason }));
                    }
                }
            }
            // freeze period start
            if let Some(id) = prop_controller.special_ids.round_start_count {
                if fi.prop_id == id {
                    events.push(GameEventInfo::FreezePeriodStart(true));
                }
            }
            if let Some(id) = prop_controller.special_ids.match_end_count {
                if fi.prop_id == id {
                    events.push(GameEventInfo::MatchEnd());
                }
            }
            let money = |new: &Variant| match (entity.props.get(&fi.prop_id), new) {
                (Some(Variant::I32(old)), Variant::I32(new)) => MoneyChange {
                    controller: entity.entity_id,
                    by: new.wrapping_sub(*old),
                },
                _ => MoneyChange {
                    controller: entity.entity_id,
                    by: 0,
                },
            };
            if special_ids.balance == Some(fi.prop_id) {
                events.push(GameEventInfo::Balance(money(result)));
            }
            if special_ids.cash_spent_this_round == Some(fi.prop_id) {
                events.push(GameEventInfo::CashSpent(money(result)));
            }
        }
    }
}

#[cfg(test)]
mod game_event_raw_string_tests {
    use super::{decode_game_event, GameEventRawKey, GameEventRawStrings, MAX_GAME_EVENT_FALLBACK_BYTES};
    use crate::first_pass::read_bits::DemoParserError;
    use csgoproto::{csvc_msg_game_event::KeyT, CsvcMsgGameEvent};
    use prost::Message;

    #[test]
    fn valid_game_event_is_unchanged() {
        let event = CsvcMsgGameEvent {
            event_name: Some("player_connect".into()),
            eventid: Some(7),
            keys: vec![KeyT {
                r#type: Some(1),
                val_string: Some("valid name".into()),
                val_long: Some(42),
                ..Default::default()
            }],
        };
        assert_eq!(decode_game_event(&event.encode_to_vec()).unwrap(), event);
    }

    #[test]
    fn invalid_utf8_in_string_key_preserves_the_event() {
        let event = GameEventRawStrings {
            event_name: Some("player_connect".into()),
            eventid: Some(7),
            keys: vec![GameEventRawKey {
                r#type: Some(1),
                val_string: Some(vec![b'A', 0xff, b'B']),
                val_long: Some(42),
                ..Default::default()
            }],
        };
        let decoded = decode_game_event(&event.encode_to_vec()).unwrap();
        assert_eq!(decoded.eventid, Some(7));
        assert_eq!(decoded.keys[0].val_string.as_deref(), Some("A\u{fffd}B"));
        assert_eq!(decoded.keys[0].val_long, Some(42));
    }

    #[test]
    fn malformed_wire_data_is_still_rejected() {
        assert!(matches!(
            decode_game_event(&[0x1a, 0x05, 0x12]),
            Err(DemoParserError::MalformedMessage)
        ));
    }

    #[test]
    fn invalid_event_name_is_still_rejected() {
        assert!(matches!(
            decode_game_event(&[0x0a, 0x01, 0xff]),
            Err(DemoParserError::MalformedMessage)
        ));
    }

    #[test]
    fn oversized_invalid_utf8_event_is_rejected() {
        let event = GameEventRawStrings {
            keys: vec![GameEventRawKey {
                val_string: Some(vec![0xff; MAX_GAME_EVENT_FALLBACK_BYTES]),
                ..Default::default()
            }],
            ..Default::default()
        };
        assert!(matches!(
            decode_game_event(&event.encode_to_vec()),
            Err(DemoParserError::MalformedMessage)
        ));
    }
}
// what is this shit
fn parse_key(key: &KeyT) -> Option<Variant> {
    match key.r#type() {
        1 => Some(Variant::String(key.val_string().to_owned())),
        2 => Some(Variant::F32(key.val_float())),
        // These seem to return an i32
        3 => Some(Variant::I32(key.val_long())),
        4 => Some(Variant::I32(key.val_short().try_into().unwrap_or(-1))),
        5 => Some(Variant::I32(key.val_byte().try_into().unwrap_or(-1))),
        6 => Some(Variant::Bool(key.val_bool())),
        7 => Some(Variant::U64(key.val_uint64())),
        8 => Some(Variant::I32(key.val_long().try_into().unwrap_or(-1))),
        9 => Some(Variant::I32(key.val_short().try_into().unwrap_or(-1))),
        _ => {
            return None;
        }
    }
}
/// More than anyone can own. A corrupt demo can name any count.
const MAX_SELLBACK_ENTRIES: u32 = 1024;

/// One thing that a player bought and can still sell back.
#[derive(Debug, Clone, PartialEq)]
pub struct SellbackEntry {
    pub def_idx: u32,
    pub cost: i32,
    /// The weapon itself. Grenades, armour and kits have none.
    pub handle: Option<u64>,
}

/// The entries that are gone from the list, and where the new ones start. Entries keep their order,
/// and a new one is put at the end.
fn compare_sellback_lists(before: &[SellbackEntry], now: &[SellbackEntry]) -> (Vec<SellbackEntry>, usize) {
    let mut gone = vec![];
    let mut rest = before;
    for (at, entry) in now.iter().enumerate() {
        let Some(place) = rest.iter().position(|old| old == entry) else {
            gone.extend_from_slice(rest);
            return (gone, at);
        };
        gone.extend_from_slice(&rest[..place]);
        rest = &rest[place + 1..];
    }
    gone.extend_from_slice(rest);
    (gone, now.len())
}

/// Which of the entries that are gone were sold back: the game takes the price off what the player has
/// spent, and gives it back. When a match restarts, only the first of the two happens.
fn sold_back(gone: &[SellbackEntry], balance: i32, spent: i32) -> Vec<SellbackEntry> {
    if spent >= 0 || balance != spent.wrapping_neg() {
        return vec![];
    }
    if gone.iter().map(|entry| i64::from(entry.cost)).sum::<i64>() == i64::from(balance) {
        return gone.to_vec();
    }
    // One was sold, and another was used on the same tick.
    gone.iter().find(|entry| entry.cost == balance).cloned().into_iter().collect()
}

#[derive(Debug, Clone, PartialEq)]
pub struct EventField {
    pub name: String,
    pub data: Option<Variant>,
}
#[derive(Debug, Clone, PartialEq)]
pub struct GameEvent {
    pub name: String,
    pub fields: Vec<EventField>,
    pub tick: i32,
}

impl Serialize for GameEvent {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        let mut map = serializer.serialize_map(Some(2))?;
        map.serialize_entry(&"tick", &self.tick)?;
        map.serialize_entry(&"event_name", &self.name)?;
        for field in &self.fields {
            map.serialize_entry(&field.name, &field.data)?;
        }
        map.end()
    }
}

#[cfg(test)]
mod sellback_tests {
    use super::*;

    fn entry(def_idx: u32, cost: i32) -> SellbackEntry {
        SellbackEntry { def_idx, cost, handle: None }
    }

    #[test]
    fn only_a_longer_list_has_a_purchase() {
        let (kit, smoke, flash) = (entry(51, 1000), entry(45, 300), entry(43, 200));
        let list = [kit.clone(), smoke.clone(), flash.clone()];
        assert_eq!(compare_sellback_lists(&[], &list), (vec![], 0));
        assert_eq!(compare_sellback_lists(&list[..1], &list), (vec![], 1));
        // The armour took a hit. The other two move up, and both are written again.
        assert_eq!(compare_sellback_lists(&list, &list[1..]), (vec![kit.clone()], 2));
        // A second flash is a purchase, although one was there already.
        let two = [flash.clone(), flash.clone()];
        assert_eq!(compare_sellback_lists(&two[..1], &two), (vec![], 1));
        // One is used and another is bought between two packets: the list is as long as before.
        assert_eq!(compare_sellback_lists(&[smoke.clone(), flash.clone()], &[flash, kit]), (vec![smoke.clone()], 1));
        assert_eq!(compare_sellback_lists(&[smoke.clone()], &[]), (vec![smoke], 0));
    }

    #[test]
    fn sold_back_is_when_the_money_comes_back() {
        let gone = [entry(45, 300), entry(43, 200)];
        assert_eq!(sold_back(&gone, 500, -500), gone);
        assert_eq!(sold_back(&gone, 200, -200), gone[1..]);
        // Used, or a kill's reward on the same tick.
        assert!(sold_back(&gone, 0, 0).is_empty());
        assert!(sold_back(&gone, 300, 0).is_empty());
        // The match restarts: what was spent goes to 0, and everyone's money is set.
        assert!(sold_back(&gone, -11_000, -500).is_empty());
    }
}
