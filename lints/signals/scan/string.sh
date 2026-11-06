# A script that hands a kill to another shell in a string (D5): the string is a
# script too, and its target is a number the script does not hold.
bash -c "kill -TERM $target"
