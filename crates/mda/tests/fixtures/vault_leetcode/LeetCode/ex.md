---
MDArtifact_Type: LeetCode
LeetCode_Type: function
LeetCode_Difficulty: easy
LeetCode_Status: unsolved
LeetCode_Algorithm: hash-map
tags: [leetcode, arrays]
---
# ex
Return the indices of the two numbers that add up to target.

```yaml leetcode
function: twoSum
params:
  - name: nums
    type: int[]
  - name: target
    type: int
returns: int[]
```

## Rules
- Use each element at most once.
- Return the indices in any order.

### Markup contract
The grader calls `twoSum(nums, target)`.

## Examples
```example
input: nums = [2,7,11,15], target = 9
output: [0,1]
```

## Tests
```json
[
  { "input": { "nums": [2,7,11,15], "target": 9 }, "expected": [0,1] }
]
```

## Setup

### JavaScript
```javascript
function twoSum(nums, target) {
  // solution here
}
```

## Solutions
