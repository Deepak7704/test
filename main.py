import unittest
from helper import subtract, div

class TestHelperFunctions(unittest.TestCase):
    
    def test_div(self):
        self.assertEqual(div(8, 4), 2)
        self.assertAlmostEqual(div(8, 89), 8 / 89)
        with self.assertRaises(ZeroDivisionError):
            div(5, 0)


    def test_sum(self):
        from io import StringIO
        import sys
        captured_output = StringIO()
        sys.stdout = captured_output
        self.assertEqual(captured_output.getvalue().strip(), "10")

if __name__ == '__main__':
    unittest.main()
