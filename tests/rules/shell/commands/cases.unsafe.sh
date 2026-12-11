cat in.txt | grep x
cat -n in.txt | grep x
cat a b | grep x
grep x in.txt
echo "$(date)"
echo "$(date)"
echo "`date`"
echo "$(date) now" $x
echo "$(date)s"
read line
read -r line
read -p "x" -r line
printf "$fmt"
printf "%s $x\n" y
printf "a$x" y
printf '%s' "$x" "a $b"
printf 'literal $x'
trap "rm $tmp" EXIT
trap 'rm $tmp' EXIT
trap "echo bye" EXIT
ls | grep txt
ps aux | grep nginx
grep x f | wc -l
egrep x f
fgrep x f
which git
test -f x && echo yes || cleanup
test -f x && echo yes || echo no
[ -n x ] && (a || b)
a && b
a || b && c
ls -l | grep txt | wc -l
which git
