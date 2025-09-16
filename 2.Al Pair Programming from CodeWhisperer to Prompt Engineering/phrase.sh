#!/usr/bin/env bash
# Usage:
# ./phrase.sh --count 5 --phrase "hello world" --reverse
# ./phrase.sh --count 3 --phrase "hello world" --capitalize

# Defaults
count=5
phrase="hello world"
reverse=0
capitalize=0

# Parse options
while [[ $# -gt 0 ]]; do
   key="$1"
   case $key in
     -c|--count)
        count="$2"
        shift
        ;;
     -p|--phrase)
        phrase="$2"
        shift
        ;;
     -r|--reverse)
        reverse=1
        ;;
     --capitalize)
        capitalize=1
        ;;
    esac
    shift
done

# Generate phrase
for ((i=0; i<count; i++)); do
  if [ "$reverse" -eq 1 ]; then
    rev_phrase=$(echo "$phrase" | rev)
    echo "$rev_phrase"

  elif [ "$capitalize" -eq 1 ]; then
    capitalized=$(echo "$phrase" | awk '{ $1 = toupper(substr($1,1,1)) substr($1,2); print }')
    echo "$capitalized"


  else
    echo "$phrase"
  fi
done
