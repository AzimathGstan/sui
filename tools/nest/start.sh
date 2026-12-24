#!/bin/bash
exec env -u HYPRLAND_INSTANCE_SIGNATURE Hyprland -c $(dirname "$0")/test.lua > $(dirname "$0")/nest.log 2>&1
