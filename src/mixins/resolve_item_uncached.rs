fn resolve_item_uncached(
    game: &Game<'_>,
    stack: &ItemStack,
    display: DisplayContext,
    owner: Option<&OwnerState>,
    seed: i32,
    hand: CitHand,
) -> ::core::ops::ControlFlow<ItemRenderState> {
    let pd_active = mod_feet::pack_disabler_item_active();
    let dye_active = mod_feet::dye_preview_item_active();
    if !pd_active && !dye_active {
        return ::core::ops::ControlFlow::Continue(());
    }
    let (sb_id, uuid, item_model, rune_key) = match stack.data() {
        ::core::option::Option::Some(data) => {
            let custom = data.other("minecraft:custom_data").and_then(|t| match t {
                ::horizon_core::nbt::Tag::Compound(c) => ::core::option::Option::Some(c),
                _ => ::core::option::Option::None,
            });
            let id = custom
                .and_then(|c| ::horizon_core::nbt::compound_field(c, "id"))
                .and_then(|t| match t {
                    ::horizon_core::nbt::Tag::String(s) => ::core::option::Option::Some(s.to_string_lossy()),
                    _ => ::core::option::Option::None,
                });
            let uuid = custom
                .and_then(|c| ::horizon_core::nbt::compound_field(c, "uuid"))
                .and_then(|t| match t {
                    ::horizon_core::nbt::Tag::String(s) => ::core::option::Option::Some(s.to_string_lossy()),
                    _ => ::core::option::Option::None,
                });
            let rune_key = custom
                .and_then(|c| ::horizon_core::nbt::compound_field(c, "runes"))
                .and_then(|t| match t {
                    ::horizon_core::nbt::Tag::Compound(rc) => rc.iter().find_map(|(k, v)| {
                        let lvl = match v {
                            ::horizon_core::nbt::Tag::Byte(b) => i32::from(*b),
                            ::horizon_core::nbt::Tag::Short(s) => i32::from(*s),
                            ::horizon_core::nbt::Tag::Int(i) => *i,
                            ::horizon_core::nbt::Tag::Long(l) => i32::try_from(*l).ok()?,
                            _ => return ::core::option::Option::None,
                        };
                        mod_feet::pack_disabler_format_rune_key(&k.to_string_lossy(), lvl)
                    }),
                    _ => ::core::option::Option::None,
                });
            let model = data
                .other("minecraft:item_model")
                .and_then(|t| match t {
                    ::horizon_core::nbt::Tag::String(s) => ::core::option::Option::Some(s.to_string_lossy()),
                    _ => ::core::option::Option::None,
                });
            (id, uuid, model, rune_key)
        }
        ::core::option::Option::None => (
            ::core::option::Option::None,
            ::core::option::Option::None,
            ::core::option::Option::None,
            ::core::option::Option::None,
        ),
    };
    let model_loaded = item_model.as_deref().is_none_or(|m| {
        let t = m.trim();
        if t.contains(':') {
            game.pack.item_renderer.models.definitions.contains_key(t)
        } else {
            game.pack
                .item_renderer
                .models
                .definitions
                .contains_key(&::std::format!("minecraft:{t}"))
        }
    });
    let rw = if pd_active {
        mod_feet::pack_disabler_resolve_rewrite(
            sb_id.as_deref(),
            uuid.as_deref(),
            item_model.as_deref(),
            rune_key.as_deref(),
            model_loaded,
        )
    } else {
        ::core::option::Option::None
    };
    let dye_rgb = if dye_active {
        mod_feet::dye_preview_item_color(&stack.item, uuid.as_deref(), sb_id.as_deref())
    } else {
        ::core::option::Option::None
    };
    if rw.is_none() && dye_rgb.is_none() {
        return ::core::ops::ControlFlow::Continue(());
    }
    let mut cloned = stack.clone();
    if let ::core::option::Option::Some(rw) = rw {
        match rw {
            mod_feet::PackDisablerItemRewrite::StripModel => {
                cloned
                    .data_mut()
                    .set_other("minecraft:item_model", ::core::option::Option::None);
            }
            mod_feet::PackDisablerItemRewrite::Replace {
                target_item,
                item_model,
                skull_profile,
            } => {
                cloned.item = ::std::sync::Arc::from(target_item.as_str());
                let checked_model = item_model.filter(|m| {
                    let t = m.trim();
                    if t.contains(':') {
                        game.pack.item_renderer.models.definitions.contains_key(t)
                    } else {
                        game.pack
                            .item_renderer
                            .models
                            .definitions
                            .contains_key(&::std::format!("minecraft:{t}"))
                    }
                });
                cloned.data_mut().set_other(
                    "minecraft:item_model",
                    checked_model.map(|m| ::horizon_core::nbt::Tag::String(m.as_str().into())),
                );
                if let ::core::option::Option::Some(profile) = skull_profile {
                    let tag = match profile {
                        mod_feet::PackDisablerSkullProfile::PlayerName(name) => {
                            ::horizon_core::nbt::Tag::compound([(
                                "name",
                                ::horizon_core::nbt::Tag::String(name.as_str().into()),
                            )])
                        }
                        mod_feet::PackDisablerSkullProfile::TextureBase64(val) => {
                            ::horizon_core::nbt::Tag::compound([(
                                "properties",
                                ::horizon_core::nbt::Tag::List(::std::vec![
                                    ::horizon_core::nbt::Tag::compound([
                                        ("name", ::horizon_core::nbt::Tag::String("textures".into())),
                                        ("value", ::horizon_core::nbt::Tag::String(val.as_str().into())),
                                    ])
                                ]),
                            )])
                        }
                    };
                    cloned
                        .data_mut()
                        .set_other("minecraft:profile", ::core::option::Option::Some(tag));
                }
            }
        }
    }
    if let ::core::option::Option::Some(rgb) = dye_rgb {
        cloned.data_mut().dyed_color = ::core::option::Option::Some(rgb);
    }
    let _guard = mod_feet::pack_disabler_enter_rewrite();
    ::core::ops::ControlFlow::Break(game.resolve_item_uncached_into(
        &cloned,
        display,
        owner,
        seed,
        hand,
        ::std::vec::Vec::new(),
    ))
}
