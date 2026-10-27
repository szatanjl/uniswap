#!/usr/bin/env node

const { writeFileSync } = require("node:fs");
const circuit = require("./circuit.json");
const key = require("./key.json");

function bi(i, mod)
{
	const m = 1n << 64n;
	let n = (BigInt(i) << 256n) % mod;

	const a = n % m;
	n /= m;
	const b = n % m;
	n /= m;
	const c = n % m;
	n /= m;

	return `BigInt::new([\n${a},\n${b},\n${c},\n${n},\n])`;
}

function fq(i)
{
	const mod = 21888242871839275222246405745257275088696311157297823662689037894645226208583n;
	return `Fq::new_unchecked(${bi(i, mod)})`;
}

function fq2(i)
{
	return `Fq2::new(\n${fq(i[0])},\n${fq(i[1])},\n)`;
}

function g1(i)
{
	return (i == null || i[2] === "0") ?
		`G1Affine::identity()` :
		`G1Affine::new_unchecked(\n${fq(i[0])},\n${fq(i[1])},\n)`;
}

function g2(i)
{
	return (i == null || (i[2][0] === "0" && i[2][1] === "0")) ?
		`G2Affine::identity()` :
		`G2Affine::new_unchecked(\n${fq2(i[0])},\n${fq2(i[1])},\n)`;
}

function fr(i)
{
	const mod = 21888242871839275222246405745257275088548364400416034343698204186575808495617n;
	return `Fr::new_unchecked(${bi(i, mod)})`;
}

function fri(i)
{
	return `(${i[0]}, ${fr(i[1])})`;
}

function frm(i)
{
	const s = Object.entries(i).map(fri).join(",\n");
	return s !== "" ? `&[\n${s},\n]` : "&[]";
}

function fmt(i)
{
	let s = Array.isArray(i) ? i.join(",\n") : i;
	let t = Array.isArray(i) ? "\t\t" : "\t";

	s = s.split("\n").map((line) => {
		const first = line.trimStart()[0];
		const last = line[line.length - 1];
		if (first === "]" || first == ")") {
			t = t.slice(1);
		}
		line = t + line;
		if (last === "[" || last === "(") {
			t += "\t";
		}
		return line;
	}).join("\n");

	return Array.isArray(i) ? `&[\n${s},\n\t]` : s.slice(1);
}

const keyStr = {
	a: fmt(key.A.map(g1)),
	b1: fmt(key.B1.map(g1)),
	b2: fmt(key.B2.map(g2)),
	c: fmt(key.C.map(g1)),
	h: fmt(key.hExps.map(g1)),

	polsA: fmt(key.polsA.map(frm)),
	polsB: fmt(key.polsB.map(frm)),

	alpha: fmt(g1(key.vk_alfa_1)),
	beta1: fmt(g1(key.vk_beta_1)),
	beta2: fmt(g2(key.vk_beta_2)),
	delta1: fmt(g1(key.vk_delta_1)),
	delta2: fmt(g2(key.vk_delta_2)),
};

const map = Object.entries(circuit.signalName2Idx).map(([k, v]) => {
	if (k === "one") {
		k = "main.one";
	}
	return k.match(/[^.[\]]+|\[[0-9]+\]/g).map((s) =>
		s.startsWith("[") ? Number(s.slice(1, -1)) : s
	).concat([v]);
}).sort((x, y) => {
	for (let i = 0; i < x.length && i < y.length; i++) {
		if (x[i] < y[i]) {
			return -1;
		} else if (x[i] > y[i]) {
			return 1;
		}
	}
	return x.length - y.length;
}).reduce((s, v, i) => {
	v = v[v.length - 1];
	return s + (i % 8 === 0 ? `\n\t${v},` : ` ${v},`);
}, "");

writeFileSync("generated.rs", `\
// DO NOT MODIFY THIS FILE.  GENERATED FROM SCRIPT.

use ark_bn254::{Fq, Fq2, G1Affine, G2Affine};
use ark_ff::BigInt;

use super::{Fr, Key};

pub const WTNS_LEN: usize = ${circuit.nSignals};
pub static WTNS_MAP: &[usize] = &[${map}\n];

pub static KEY: Key = Key {
	a: ${keyStr.a},
	b1: ${keyStr.b1},
	b2: ${keyStr.b2},
	c: ${keyStr.c},
	h: ${keyStr.h},

	pols_a: ${keyStr.polsA},
	pols_b: ${keyStr.polsB},

	alpha: ${keyStr.alpha},
	beta1: ${keyStr.beta1},
	beta2: ${keyStr.beta2},
	delta1: ${keyStr.delta1},
	delta2: ${keyStr.delta2},
};
`);
