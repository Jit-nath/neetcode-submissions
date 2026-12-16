class Solution:
    def isAnagram(self, s: str, t: str) -> bool:
        seen = {}

        if len(s) != len(t):
            return False

        for ch in s:
            fl = ord(ch)
            if fl in seen:
                seen[fl] += 1
            else:
                seen[fl] = 1

        for ch in t:
            fl = ord(ch)
            if fl in seen:
                seen[fl] -= 1
            else:
                return False

        for count in seen.values():
            if count != 0:
                return False

        return True