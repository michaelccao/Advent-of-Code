#!/bin/bash
directions=$(<"../Data/Day02.txt")
directions=$(grep -o . <<< $directions)
declare -A positions=([r]=0 [o]=1 [y]=2 [g]=3 [b]=4 [v]=5)
total=0
current="r"

while read pos
    do
        b=${positions[$pos]}
        a=${positions[$current]}
        (( total += b-a ))
        if (( $b <= $a )); then
            (( total += 6 ))
        fi
        current=$pos
    done <<< $directions
echo $total

declare -A key=([r]=0 [o]=5 [y]=4 [g]=3 [b]=2 [v]=1)
worst_directions=$(
    while read pos
        do
            echo "${pos},${key[$pos]}"
        done <<< $directions
)
worst_directions=$(sort -n -t "," -k2 <<< $worst_directions)

total=0
current="r"
while IFS="," read pos val; do
    b=${positions[$pos]}
    a=${positions[$current]}
    (( total += b-a ))
    if (( $b <= $a )); then
        (( total += 6 ))
    fi
    current=$pos
done <<< $worst_directions
echo $total