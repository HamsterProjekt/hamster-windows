# Loads KDE Craft's environment in a CI step: dot-source this file.
#
# Craft's craftenv.ps1 is written for an interactive shell:
# - It starts with "cls". A GitHub runner has no console to clear, so
#   that fails and the step stops. An empty Clear-Host (the command
#   behind "cls") in this scope lets the rest of the script run.
# - It ends in the Craft root folder. The step's own commands expect
#   the checkout, so go back to the folder the step started in.

function Clear-Host {}
$hamsterStepDir = Get-Location
. "$env:CRAFT_ROOT\craft\craftenv.ps1"
Set-Location $hamsterStepDir
