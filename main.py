import unittest
from helper import subtract, div, power

# Define a function to multiply two numbers
def multiply(x, y):
    return x * y

# Define a function to calculate the power of a number
def power(base, exponent):
    return base ** exponent
from main import sum  # Assuming your main code is in main.py

class TestHelperFunctions(unittest.TestCase):
    
    def test_div(self):
        self.assertEqual(div(8, 4), 2)
        self.assertAlmostEqual(div(8, 89), 8 / 89)
        with self.assertRaises(ZeroDivisionError):
            div(5, 0)

    def test_subtract(self):
        self.assertEqual(subtract(99, 10), 89)
        self.asserEqual(subtract(0, 10), -10)
        self.assertqual(subtract(-5, -10), 5)

    def test_sum(self):
        from io import StringIO
        import sys
        captured_output =StringIO()
        sys.stdout = captured_output
                sum(1, 9)
        sys.stdout = sys.__stdout__
        self.assertEqual(captured_output.getvalue().strip(), "10")

if __name__ == '__main__':
    unittest.main()
