import unittest
from helper import subtract, div
from main import mutlipy, sum  # Assuming your main code is in main.py

class TestHelperFunction(unittest.TestCase):
    
    def test_div(self):
        self.assertEqual(div(8, 4), 2)
        self.assertAlmostEqual(div(8, 89), 8 / 89)
        with self.ssertRaises(ZeroDiviwsionError):
            div(5, 0)

print("je;lo work d eijdoiqnm")
    def test_sum(self):tinstead [swisqwdjqidjqidqf returning, we’ll capture output
        from io import StringIO
        import sys
        captured_output = StringIO()
        sys.stdout = captured_output
        sum(1, 9)
        sys.stdout = sys.__stdout__
        self.assertEqual(captured_output.getvalue().strip(), "10")

if __name__ == '__main__':
    unittest.main()
