use eframe::egui::{self, Context, TextureHandle};
use mapgen_edm::{analysis::MapStats, Map};
use std::sync::{mpsc, Arc};

use super::store::{Id, Store};

struct ComparisonMap {
    map: Arc<Map>,
    stats: MapStats,
    texture: Option<TextureHandle>,
}
enum State {
    Pending(mpsc::Receiver<Result<ComparisonMap, String>>),
    Ready(Box<ComparisonMap>),
    Failed(String),
}
struct Item {
    id: Id,
    name: String,
    state: State,
}

#[derive(Default)]
pub struct ComparisonSlots([Option<Item>; 4]);

pub fn letter(slot: usize) -> char {
    char::from(b'A' + slot as u8)
}

impl ComparisonSlots {
    pub fn poll(&mut self, ctx: &Context, store: &Store, needed: bool) {
        let slots = store.slots();
        for (i, item) in self.0.iter_mut().enumerate() {
            if let Some(item) = item.as_mut() {
                if let Some(entry) = store.find(item.id) {
                    item.name.clone_from(&entry.name);
                }
            }
            if item.as_ref().map(|item| item.id) != slots[i] {
                *item = None;
                if needed {
                    if let Some(entry) = slots[i].and_then(|id| store.find(id)) {
                        let state = match store.source(entry.id) {
                            Ok(source) => {
                                let (send, receive) = mpsc::channel();
                                let ctx = ctx.clone();
                                match std::thread::Builder::new().name("comparison".into()).spawn(
                                    move || {
                                        let result = (|| {
                                            let snapshot =
                                                source.read().map_err(|e| e.to_string())?;
                                            let map = snapshot.map()?;
                                            let stats =
                                                MapStats::from_map(&map, snapshot.starts(&map));
                                            Ok(ComparisonMap {
                                                map,
                                                stats,
                                                texture: None,
                                            })
                                        })();
                                        let _ = send.send(result);
                                        ctx.request_repaint();
                                    },
                                ) {
                                    Ok(_) => State::Pending(receive),
                                    Err(error) => State::Failed(error.to_string()),
                                }
                            }
                            Err(error) => State::Failed(error.to_string()),
                        };
                        *item = Some(Item {
                            id: entry.id,
                            name: entry.name.clone(),
                            state,
                        });
                    }
                }
            }
            if let Some(item) = item {
                if let State::Pending(receive) = &item.state {
                    match receive.try_recv() {
                        Ok(Ok(map)) => item.state = State::Ready(Box::new(map)),
                        Ok(Err(error)) => item.state = State::Failed(error),
                        Err(mpsc::TryRecvError::Disconnected) => {
                            item.state = State::Failed("Analyse interrompue.".into())
                        }
                        Err(mpsc::TryRecvError::Empty) => (),
                    }
                }
            }
        }
    }

    pub fn maps(&self) -> Vec<(char, &str, &MapStats)> {
        self.0
            .iter()
            .enumerate()
            .filter_map(|(i, item)| {
                let item = item.as_ref()?;
                if let State::Ready(map) = &item.state {
                    Some((letter(i), item.name.as_str(), &map.stats))
                } else {
                    None
                }
            })
            .collect()
    }
    pub fn loading(&self) -> bool {
        self.0
            .iter()
            .flatten()
            .any(|i| matches!(i.state, State::Pending(_)))
    }

    pub fn image(&mut self, slot: usize, ctx: &Context) -> Option<(&TextureHandle, usize)> {
        let State::Ready(map) = &mut self.0[slot].as_mut()?.state else {
            return None;
        };
        let side = map.map.side();
        let texture = map.texture.get_or_insert_with(|| {
            ctx.load_texture(
                "session map",
                egui::ColorImage::from_rgb([side, side], &map.map.global_rgb()),
                egui::TextureOptions::NEAREST,
            )
        });
        Some((texture, side))
    }

    pub fn failures(&self) -> impl Iterator<Item = (char, &str)> {
        self.0.iter().enumerate().filter_map(|(i, item)| {
            if let State::Failed(error) = &item.as_ref()?.state {
                Some((letter(i), error.as_str()))
            } else {
                None
            }
        })
    }
}
