#!/bin/bash
declare -A count

while IFS= read -r line; do
    ((count[$line]++))
done < "../Data/Day01.txt"

sorted=$(for num in "${!count[@]}"
do
    echo "${num} ${count[$num]}"
done | sort -rn -k2)

lines=$(echo "$sorted" | wc -l)
p1=1
p2=1
n=0
while IFS= read -r line; do
    read -r num count <<< "$line"
    if ((++n<4)); then
        p1=$(($p1*$num))
    elif ((n+3>lines)); then
        p2=$(($p2*$num))
    fi
done <<< "$sorted"

echo -e "$p1\n$p2"