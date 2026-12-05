# 2469. Convert the Temperature

## What I learned
- Python lists can return multiple calculated values in a specific order.
- Direct expressions can be used inside a return statement without needing intermediate variables.
- Temperature conversion formulas:
  - Kelvin = Celsius + 273.15
  - Fahrenheit = Celsius × 1.8 + 32

## Approach
- Calculate the Kelvin value using the Celsius temperature plus 273.15.
- Calculate the Fahrenheit value using Celsius multiplied by 1.8, then add 32.
- Return both values in a list, with Kelvin first.

## Complexity
- **Time:** \(O(1)\) — only two calculations are performed.
- **Space:** \(O(1)\) — the returned list always contains two values.
