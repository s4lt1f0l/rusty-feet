fn resolve_item(
    game: &Game<'_>,
    stack: &ItemStack,
    display: DisplayContext,
    owner: Option<&OwnerState>,
    seed: i32,
    hand: CitHand,
) -> ::core::ops::ControlFlow<ItemRenderState> {
    if !mod_feet::pack_disabler_item_active() {
        return ::core::ops::ControlFlow::Continue(());
    }
    let (sb_id, uuid, item_model) = match stack.data() {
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
            let model = data
                .other("minecraft:item_model")
                .and_then(|t| match t {
                    ::horizon_core::nbt::Tag::String(s) => ::core::option::Option::Some(s.to_string_lossy()),
                    _ => ::core::option::Option::None,
                });
            (id, uuid, model)
        }
        ::core::option::Option::None => (
            ::core::option::Option::None,
            ::core::option::Option::None,
            ::core::option::Option::None,
        ),
    };
    let ::core::option::Option::Some(rw) = mod_feet::pack_disabler_resolve_rewrite(
        sb_id.as_deref(),
        uuid.as_deref(),
        item_model.as_deref(),
    ) else {
        return ::core::ops::ControlFlow::Continue(());
    };
    let mut cloned = stack.clone();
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
            cloned.data_mut().set_other(
                "minecraft:item_model",
                item_model.map(|m| ::horizon_core::nbt::Tag::String(m.as_str().into())),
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
    let _guard = mod_feet::pack_disabler_enter_rewrite();
    ::core::ops::ControlFlow::Break(game.resolve_item_in_hand(&cloned, display, owner, seed, hand))
}
