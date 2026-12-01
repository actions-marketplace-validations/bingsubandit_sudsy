# Sourced by the scripts that use a build slot, after `cd` to the worktree root. With $SUDSY_OPS set
# (an outside setup of the machine), $SUDSY_OPS/scripts/slot.sh decides CARGO_TARGET_DIR and defines
# claim_slot, touch_changed and sweep_slot. Without it, CARGO_TARGET_DIR is used as set (cargo's
# default is target/) and the three functions do nothing.
if [ -n "${SUDSY_OPS:-}" ] && [ -f "$SUDSY_OPS/scripts/slot.sh" ]; then
  . "$SUDSY_OPS/scripts/slot.sh"
else
  claim_slot() { :; }
  touch_changed() { :; }
  sweep_slot() { :; }
fi
