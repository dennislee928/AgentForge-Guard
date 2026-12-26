// SPDX-FileCopyrightText: 2026 Pei-Chen Lee
//
// SPDX-License-Identifier: MIT OR Apache-2.0

package main

import "testing"

func TestGreeting(t *testing.T) {
	if got := Greeting(""); got != "hello, world" {
		t.Fatalf("got %q", got)
	}
	if got := Greeting("afg"); got != "hello, afg" {
		t.Fatalf("got %q", got)
	}
}
