fn hotbar_steady() -> ::core::ops::ControlFlow<bool> {
    if mod_feet::pack_disabler_hotbar_uncached() {
        return ::core::ops::ControlFlow::Break(false);
    }
    ::core::ops::ControlFlow::Continue(())
}
