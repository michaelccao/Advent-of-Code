#!/bin/bash
# Slow
function match() {
    for (( i=0; i<${#1}; i++ )); do
        c="${1:i:1}"
        for (( j=i+$2; j<${#1}; j+=$2 )); do
            c2="${1:j:1}"
            if [[ $c == "?" ]]; then
                c=$c2
            elif [[ $c2 == "?" ]]; then
                continue
            elif [[ $c != $c2 ]]; then
                return 1
            fi
        done
    done
    return 0
}

function shortest() {
    for (( n=1; n<${#1}; n++ )); do
        if match "$1" n; then
            echo $n
            return 0
        fi
    done
    echo ${#1}
    return 0
}


p1=0
while read -r line || [ -n "$line" ]; do
    (( p1+=$(shortest "${line}") ))
done < "../Data/Day04.txt"

echo $p1

long_instruct=$(tr -d "\n" < "../Data/Day04.txt")
echo $(shortest "$long_instruct")