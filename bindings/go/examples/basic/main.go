package main

import (
	"fmt"
	hanja "github.com/keonho-kim/no-more-cn-in-ko/bindings/go"
	"log"
)

func main() {
	out, err := hanja.Convert("學校에서 音乐과 娱乐을 설명합니다.")
	if err != nil {
		log.Fatal(err)
	}
	fmt.Println(out)
}
