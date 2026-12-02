from typing import List
from functools import reduce

from src.utils.utils import read_input

class Link:
    def __init__(self, val: str):
        self.values = [int(n) for n in val[1:-1].split(',')]

    def __repr__(self):
        return f"Link({self.values})"
    
class Machine2:
    def __init__(self, val: str):
        segments = [s for s in val.split(' ')]
        self.target = [c == "#" for c in segments[0][1:-1]]
        self.jolt = [int(n) for n in segments[-1][1:-1].split(',')]
        self.links = [Link(s) for s in segments[1:-1]]
        self.solve()

    def solve(self):
        matrix = [[] for _ in self.jolt]
        for i in range(len(self.jolt)):
            for j, link in enumerate(self.links):
                matrix[i].append(link.values[i] if i < len(link.values) else 0)
            matrix[i].append(self.jolt[i])
        print(matrix)

    def __repr__(self):
        return f"Machine(jolt:{self.jolt}, links:{self.links})"

class Machine1:
    def __init__(self, val: str):
        segments = [s for s in val.split(' ')]
        self.target = [c == "#" for c in segments[0][1:-1]]
        self.jolt = [int(n) for n in segments[-1][1:-1].split(',')]
        self.links = [Link(s) for s in segments[1:-1]]
        self.best = None
        self.solve()

    def solve(self):
        state = [False for n in range(len(self.target))]
        current_solution = []
        self.solve_r(0, state, current_solution)

    def solve_r(self, idx: int, state: List[bool], current_solution: List[bool]):
        if idx >= len(self.links):
            return
        
        # print(f"{" " * idx}{state}{current_solution}")
        current_solution.append(False)
        self.set_best_solution(state, current_solution)
        self.solve_r(idx + 1, state, current_solution)
    
        current_solution[-1] = True
        self.apply(state, len(current_solution) - 1)
        self.set_best_solution(state, current_solution)
        self.solve_r(idx + 1, state, current_solution)
        
        self.apply(state, len(current_solution) - 1)
        current_solution.pop()
    
    def set_best_solution(self, state: List[bool], current_solution: List[bool]):
        if not self.is_valid(state):
            return
        sol = Machine1.get_sol(current_solution)
        if self.best is None:
            self.best = sol
            return
        if len(self.best) > len(sol):
            self.best = sol
            return
    
    def get_sol(current_solution: List[bool]):
        s = []
        for idx in range(len(current_solution)):
            if current_solution[idx]:
                s.append(idx)
        return s

    def apply(self, state: List[bool], idx: int):
        for n in self.links[idx].values:
            state[n] = not state[n]

    def is_valid(self, state: List[bool]):
        for i in range(len(state)):
            if self.target[i] != state[i]:
                return False
        return True

    def __repr__(self):
        return f"Machine(target:{self.target}, jolt:{self.jolt}, links:{self.links}, best:{self.best})"

def get_input() -> List[str]:
    return read_input('10').split('\n')

def get_machines_1() -> List[Machine1]:
    return [Machine1(s) for s in get_input()]
def get_machines_2() -> List[Machine1]:
    return [Machine2(s) for s in get_input()]

def part1():
    machines = get_machines_1()

    total = 0

    for m in machines:
        print(m)
        total += len(m.best)

    print(total)

def part2():
    machines = get_machines_2()

    # for m in machines:
    #     print(m)

def solve():
    # part1()
    part2()
