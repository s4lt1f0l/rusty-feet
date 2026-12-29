fn dye_layer_color(
    undyed: Option<u32>,
    stack: Option<&ItemStack>,
) -> ::core::ops::ControlFlow<u32> {
    if !mod_feet::dye_preview_local_armor_active() || undyed.is_none() {
        return ::core::ops::ControlFlow::Continue(());
    }
    let ::core::option::Option::Some(stack) = stack else {
        return ::core::ops::ControlFlow::Continue(());
    };
    let (sb_id, uuid) = match stack.data() {
        ::core::option::Option::Some(data) => {
            let custom = data.other("minecraft:custom_data").and_then(|t| match t {
                ::horizon_core::nbt::Tag::Compound(c) => ::core::option::Option::Some(c),
                _ => ::core::option::Option::None,
            });
            let id = custom
                .and_then(|c| ::horizon_core::nbt::compound_field(c, "id"))
                .and_then(|t| match t {
                    ::horizon_core::nbt::Tag::String(s) => {
                        ::core::option::Option::Some(s.to_string_lossy())
                    }
                    _ => ::core::option::Option::None,
                });
            let uuid = custom
                .and_then(|c| ::horizon_core::nbt::compound_field(c, "uuid"))
                .and_then(|t| match t {
                    ::horizon_core::nbt::Tag::String(s) => {
                        ::core::option::Option::Some(s.to_string_lossy())
                    }
                    _ => ::core::option::Option::None,
                });
            (id, uuid)
        }
        ::core::option::Option::None => (
            ::core::option::Option::None,
            ::core::option::Option::None,
        ),
    };
    if let ::core::option::Option::Some(abgr) =
        mod_feet::dye_preview_armor_abgr(&stack.item, uuid.as_deref(), sb_id.as_deref())
    {
        return ::core::ops::ControlFlow::Break(abgr);
    }
    ::core::ops::ControlFlow::Continue(())
}
