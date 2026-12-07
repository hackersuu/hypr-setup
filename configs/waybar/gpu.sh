read v < /sys/bus/pci/devices/0000:01:00.0/$1; echo "{\"text\":\"$2 $v%\",\"class\":\"p$((v/10*10))\"}"
