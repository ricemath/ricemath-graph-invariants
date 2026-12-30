// DO NOT EDIT: written by tools/gen_kotlin.py from the Java sources.
package com.ricemath.graphinvariants.kotlin

import com.ricemath.graphinvariants.GraphInvariants

/** A simple graph of at most 32 vertices. */
typealias Graph = GraphInvariants.Graph

/** An exact unsigned 128-bit result. */
typealias UInt128 = GraphInvariants.UInt128

/** An exact signed 128-bit result. */
typealias Int128 = GraphInvariants.Int128

/** A polynomial with exact coefficients. */
typealias Polynomial = GraphInvariants.Polynomial

/** A Tutte polynomial with exact coefficients. */
typealias Tutte = GraphInvariants.Tutte

/** The kind of a C error. */
typealias ErrorKind = GraphInvariants.ErrorKind

/** The error that a failed call throws, with all C details. */
typealias InvariantsException = GraphInvariants.GraphInvariantsException
