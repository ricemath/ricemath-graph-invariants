<?php

declare(strict_types=1);

namespace RiceMath\GraphInvariants;

/** A simple undirected graph: n vertices and the adjacency bit set of each vertex (32 values). */
final readonly class Graph
{
    /** @param list<int> $adjacency */
    public function __construct(public int $n, public array $adjacency)
    {
    }

    /** Tell if vertices u and v are joined. */
    public function hasEdge(int $u, int $v): bool
    {
        return $u >= 0 && $v >= 0 && $u < 32 && $v < 32 && (($this->adjacency[$u] ?? 0) >> $v & 1) === 1;
    }
}
