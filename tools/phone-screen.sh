#!/bin/bash
# Prints the texts and bounds on the phone's screen (adb, uiautomator): phone-screen.sh [max lines]
adb shell uiautomator dump /sdcard/Download/.ui.xml >/dev/null 2>&1
adb exec-out cat /sdcard/Download/.ui.xml | grep -oP '(text|content-desc)="[^"]+"[^>]*?bounds="[^"]+"' | sed -E 's/ (resource-id|class|package|check|click|enabl|focus|scroll|long|pass|select|index)[a-z-]*="[^"]*"//g' | head -${1:-40}
adb shell rm -f /sdcard/Download/.ui.xml
