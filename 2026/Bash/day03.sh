#!/bin/bash
# Slow
row=0
trees=()
declare -A tree_set
while IFS= read line || [ -n "$line" ]; do
    for ((i=0;i<=${#line};i++)); do
        if [[ "${line:$i:1}" == "#" ]]; then
            trees+=("${row},${i}")
            tree_set["${row},${i}"]=1
        fi
    done
    ((row++))
done < "../Data/Day03.txt"

p1=0
p2=0

for ((i=0;i<${#trees[@]};i++)); do
    IFS="," read -r x y <<< "${trees[$i]}"
    for ((j=i+1;j<${#trees[@]};j++)) do
        IFS="," read -r x2 y2 <<< "${trees[$j]}"
        dx=$(( x2-x ))
        dy=$(( y2-y ))
        x3=$(( x+dy ))
        y3=$(( y-dx ))
        x4=$(( x2+dy ))
        y4=$(( y2-dx ))

        t3="${x3},${y3}"
        t4="${x4},${y4}"
        
        if [[ -v tree_set[$t3] && -v tree_set[$t4] ]] && (( dy >= 0 )); then
            (( p2++ ))
            if (( dx == 0 )); then
                (( p1++ ))
                (( p2-- ))
            fi
        fi
    done
done

echo -e "${p1}\n${p2}"