#!/bin/sh

DAY=$1

if [[ -z $DAY ]]; then
  echo "Day number must be specified. Usage: ./load_input.sh 1"
  exit 1
fi

if [[ ! -s .token ]]; then
  echo "You must specify your personal AoC token in file '.token'"
  exit 1
fi

TOKEN="$(cat .token)"

curl -b "session=$(cat .token)" https://adventofcode.com/2026/day/$DAY/input -o inputs/day_$DAY.txt
