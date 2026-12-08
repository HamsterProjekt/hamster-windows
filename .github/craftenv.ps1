# Loads KDE Craft's environment in a CI step: dot-source this file.
#
# Craft's craftenv.ps1 starts with "cls". A GitHub runner has no console
# to clear, so that fails, and the step stops. An empty Clear-Host (the
# command behind "cls") in this scope lets the rest of the script run.

function Clear-Host {}
. "$env:CRAFT_ROOT\craft\craftenv.ps1"
