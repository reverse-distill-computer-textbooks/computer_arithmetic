# A · How Arithmetic Hardware Evolved

The historical coverage originally occupied chapter 28; the second edition preserves it in Appendix A.

**Learning outcomes.** Place the course's main arithmetic ideas (carries, recoding, floating point, pipelining, vectors, multiply-accumulate) in the era that introduced them, name the constraint that drove each, and use the startup-plus-steady-state model for vector machines.

## A.1 The historical constraints explain the devices

Past arithmetic designs show tradeoffs between the number of components, reliability, representation, and timing. Study the constraints before dismissing an old design as unnecessarily complicated. A historical method may work well today in a resource-limited special case even when it is a poor default for general-purpose processors.

**Mechanical era (1600s–1930s).** The abacus and counting boards already used a positional representation. Napier's logarithms (1614) turned multiplication into addition, which the slide rule (about 1620s) mechanised in analogue form; this is the same idea as logarithmic number systems (Chapter 17). Schickard (1623) and Pascal (1642) built gear-based adders; the central engineering problem was the **carry**: a carry rippling through many wheels needs force and time, the mechanical version of the ripple-carry delay. Leibniz's stepped drum (1670s) made repeated addition practical for multiplication,, and stepped-drum calculators were manufactured for over a century. Babbage's Difference Engine (from 1822) tabulated polynomials by finite differences using only additions; his Analytical Engine (1830s) separated a "mill" (arithmetic) from a "store" (memory).

**Electromechanical and early electronic era (1930s–1950s).** Relays and vacuum tubes were slow and unreliable, so designers minimised component count. Zuse's Z3 (1941) used relays, binary arithmetic and a form of floating point. The Harvard Mark I (1944) was electromechanical and decimal. ENIAC (completed 1945) was electronic but decimal, with ring counters per digit. The stored-program reports of the mid-1940s argued for **binary** arithmetic because it gives the simplest reliable circuits, and machines such as EDSAC (1949) followed. Arithmetic was usually **bit-serial**: one adder reused over the word, trading time for scarce hardware (Chapter 25's digit-serial idea in its oldest form). Booth's recoding (1951) was invented to speed up serial multiplication by skipping runs of 1s.

**Transistor era ideas (late 1950s–1960s).** Cheaper transistors made parallel arithmetic affordable: carry-lookahead adders (1958), Wallace (1964) and Dadda (1965) carry-save multiplier trees, and SRT division (late 1950s).

## A.2 How early machines obtained higher rates

Early high-performance computers devoted area and design effort to local storage, fast arithmetic paths, and overlap. A large peak rate was useful only if operands arrived on time. Use historical examples to separate the architectural principle of keeping units busy from specific components, circuits, or clocks that no longer apply.

- **IBM 7030 "Stretch" (1961)** overlapped instruction fetch and execution (look-ahead), an early form of pipelining.
- **CDC 6600 (1964)** had ten independent functional units (adders, multipliers, divider, shifter, …) and a *scoreboard* that let instructions issue to free units while earlier ones were still running: parallelism through multiple units rather than one faster unit.
- **IBM System/360 Model 91 (1967)** had a pipelined floating-point unit with fast carry-save multiplication, Goldschmidt-style convergence division (Chapter 16) and the Earle latch (Chapter 25), plus dynamic scheduling of instructions to keep the units busy.

The common principle: make each arithmetic unit fast, then *keep it busy* with independent work.

## A.3 Vectors amortize control and startup

Vector machines issue an operation over many elements and pipeline arithmetic and data movement. Long vectors reduce per-element control overhead and amortize startup; short vectors and frequently conflicting accesses may underutilize the design. Use the steady-state plus startup model rather than comparing scalar instruction counts alone.

Early vector machines (the CDC STAR-100, 1974) streamed operands from memory to memory, so startup was long. The **Cray-1 (1976)** introduced vector *registers* (eight registers of 64 elements), deeply pipelined functional units and **chaining**: the result stream of one vector unit fed another directly (e.g. a multiply chained into an add), so a multiply-add sequence produced about two results per cycle once full.

**Model.** A vector operation of length N on a pipeline with startup s cycles takes about s + N cycles, giving a rate N/(s + N) results per cycle. The *half-performance length* N₁/₂ is the vector length at which half the peak rate is reached: N/(s + N) = 1/2 ⇒ N₁/₂ = s.

## A.4 The recurring arithmetic of signals

Signal processing repeatedly applies structured arithmetic such as multiply-accumulate to streams. It rewards predictable throughput, narrow precision where justified, and explicit scaling or saturation. Use specialized arithmetic when the algorithm and error budget are understood; a nominally efficient accumulator is inadequate if it silently wraps in the application's real operating range.

Single-chip digital signal processors arrived around 1980 (e.g. the Texas Instruments TMS32010, 1983). Their arithmetic ideas were: a single-cycle hardware **multiply-accumulate** (MAC) unit; fixed-point fractional (Q) formats; an accumulator wider than the product, with **guard bits** so many products sum without overflow; **saturating** arithmetic instead of wraparound; and separate program and data memories so operands arrive every cycle. FIR filters (Chapter 28's distributed arithmetic) and FFTs are the canonical workloads.

## A.5 High arithmetic density in small devices

Modern personal systems can integrate multiple kinds of arithmetic engines and deliver substantial peak performance. Realized throughput still depends on useful parallel work, power limits, memory traffic, and software mapping. Compare a portable target and a large system on a measured problem and a sustained operating point, not just the sum of advertised peak rates.

- **Floating-point standardisation.** The Intel 8087 coprocessor (1980) implemented a draft of what became **IEEE 754-1985**, which fixed formats, rounding modes, denormals (subnormals) and exceptions (Chapters 17–20). The 2008 revision added the fused multiply-add, decimal formats and a 16-bit binary format; a 2019 revision followed.
- **Integration.** FPUs moved on-chip (e.g. the Intel 80486, 1989); SIMD extensions (MMX 1997, SSE 1999) brought vector arithmetic to desktops; graphics processors became general-purpose data-parallel engines in the mid-2000s.
- **A cautionary tale.** The 1994 Pentium division flaw came from missing entries in the lookup table of an SRT divider (Chapter 14): a reminder that fast arithmetic needs formal verification of tables and recurrences.
- **Today.** Energy is the limiting resource (Chapter 26): hence low-precision formats for machine learning (bfloat16, 8-bit), matrix engines (systolic arrays, Chapter 25) and FPGA accelerators (Chapter 28).

## A.6 Use old principles to evaluate new claims

When learning a new arithmetic method, locate its number representation, reuse pattern, accuracy goal, and limiting resource. Compare it with an established baseline at equivalent workload and error tolerance. Track original papers and author errata, and treat claims about future implementations as hypotheses requiring measurements rather than as design guarantees.

**Recurring themes across the eras.**

```text
constraint of the era            arithmetic idea it produced
scarce, unreliable components → serial arithmetic, binary, Booth recoding
slow carries                   → lookahead, carry-save, redundant digits
expensive multipliers          → recoding, trees, tables, distributed arithmetic
idle units, memory latency     → pipelining, multiple units, vectors, chaining
streaming signals              → MAC, guard bits, saturation
energy and heat                → low precision, voltage scaling, specialised engines
```

The field's main forum is the IEEE Symposium on Computer Arithmetic (ARITH), held since the late 1960s.

## Review questions

**Q1 (worked check).** A historical vector model takes 12 startup cycles and then emits one result per cycle. Using startup plus N output cycles, compare 16 and 128 results. What if memory delivers only one element every two cycles?

**Answer.** 16 results take 28 cycles (16/28 = 0.57 result/cycle); 128 take 140 (0.91 result/cycle). N₁/₂ = 12. If memory supplies one element every two cycles, the steady-state rate cannot exceed 0.5 result/cycle for an uncached single-input stream, whatever the pipeline can do.

**Q2.** Why did early stored-program machines favour binary over decimal arithmetic, and why did many of them add serially?

**Answer.** Binary needs only two-state devices, giving the simplest and most reliable circuits per digit; serial addition reuses one adder for the whole word, minimising the number of scarce, failure-prone tubes at the cost of time.

**Q3.** Name two arithmetic features that distinguish a classic DSP from a general-purpose processor of the same period, and the reason for each.

**Answer.** A single-cycle MAC unit (FIR and FFT kernels are dominated by multiply-accumulate) and a wide accumulator with guard bits plus saturation (to sum many fixed-point products without overflow and to clip, rather than wrap, on overflow).

**Q4.** What does chaining add to a vector machine? Give the steady-state rate of a chained multiply-add.

**Answer.** It forwards each element of one unit's result stream directly into another unit without waiting for the whole vector, so both units work concurrently: about two floating-point operations per cycle after both pipelines fill.

**Q5.** What should you normalise when comparing a new arithmetic engine to an old one?

**Answer.** Match workload, numerical quality (precision and error) and sustained operating conditions (power, memory bandwidth) before comparing throughput or energy; peak rates alone mislead.
