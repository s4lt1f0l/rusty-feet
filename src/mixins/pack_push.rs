fn pack_push(game: &mut Game<'_>, p: &ResourcePackPush) -> ::core::ops::ControlFlow<()> {
    if mod_feet::pack_disabler_on_pack_push(&p.url) {
        game.send_pack_status(p.id, action::ACCEPTED);
        game.send_pack_status(p.id, action::DOWNLOADED);
        game.send_pack_status(p.id, action::SUCCESSFULLY_LOADED);
        return ::core::ops::ControlFlow::Break(());
    }
    ::core::ops::ControlFlow::Continue(())
}
