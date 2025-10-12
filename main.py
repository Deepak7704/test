import unittest
from helper import subtract, div
from main import mutlipy, sum  # Assuming your main code is in main.py

class TestHelperFunctions(unittest.TestCase):
    
            div(5, 0))

    def test_subtract(self):
        self.asserEqual(subtract(0, 10), -10)
        self.assertqual(subtract(-5, -10), 5)
    print("hello")
    def test_sum(self):
        import s
        captured_output = StringIO()
        sys.stdout = cptured_output
        sum(1, 9)
        sys.stdout = sys.__stdot_
        self.assertEqual(capured_output.getvalue().strip(), "10")

if __name__ == '__main__':
    unittest.main()
