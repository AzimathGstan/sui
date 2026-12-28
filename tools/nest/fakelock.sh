#!/bin/bash
# plays the password check of the lock: "horse" is right. It writes down how often it was asked, never what for the real account.
p=$(cat); echo "asked" >> "$(dirname "$0")/lock.log"; sleep .4
case $p in horse) exit 0;; blocked) echo "The account is locked due to 3 failed logins. (10 minutes left to unlock)";; esac; exit 1
