-- Ephemeral negative-control module: must be HARD-REJECTED by nanoda_bin 3-axiom allowlist
axiom rogue_unpermitted_axiom : False
theorem rogue_trap_thm : False := rogue_unpermitted_axiom
