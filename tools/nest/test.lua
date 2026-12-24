hl.config({ misc = { disable_hyprland_logo = true, disable_splash_rendering = true, force_default_wallpaper = 0 }, ecosystem = { no_update_news = true, no_donation_nag = true } })
for i = 1, 9 do hl.bind("SUPER + " .. i, hl.dsp.focus({ workspace = i + 10 })); hl.bind("SUPER + " .. i, hl.dsp.focus({ workspace = i })) end
